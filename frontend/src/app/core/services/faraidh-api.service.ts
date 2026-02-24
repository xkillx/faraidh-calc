import { Injectable, inject } from '@angular/core';
import { HttpClient, HttpParams, HttpHeaders } from '@angular/common/http';
import { Observable, throwError, of, timer } from 'rxjs';
import { catchError, map, shareReplay, timeout } from 'rxjs/operators';
import {
  CalculationRequest,
  CalculationResponse,
  CalculationDetailResponse,
  CalculationsListResponse,
  ErrorResponse,
  HealthResponse,
} from '../models/calculator.models';

/**
 * Helper types for mapping UI types to backend types
 */
export type UiHeirType =
  | 'husband'
  | 'wife'
  | 'son'
  | 'daughter'
  | 'father'
  | 'mother'
  | 'paternal_grandfather'
  | 'full_sister'
  | 'paternal_half_sister'
  | 'maternal_half_sibling';

export interface UiHeirInput {
  type: UiHeirType;
  count: number;
  names?: string[];
}

export interface UiEstateData {
  estate_amount: number;
  debt: number;
  will_amount: number;
}

/**
 * Mapping function to convert UI heir types to backend heir types
 */
function mapUiHeirTypeToBackend(uiType: UiHeirType): string {
  const mapping: Record<UiHeirType, string> = {
    husband: 'Husband',
    wife: 'Wife',
    son: 'Son',
    daughter: 'Daughter',
    father: 'Father',
    mother: 'Mother',
    paternal_grandfather: 'PaternalGrandfather',
    full_sister: 'FullSister',
    paternal_half_sister: 'PaternalHalfSister',
    maternal_half_sibling: 'MaternalBrother', // Using Brother as default
  };
  return mapping[uiType];
}

/**
 * Helper function to format number as string for backend
 */
function formatAmount(amount: number | string): string {
  if (typeof amount === 'string') {
    return amount;
  }
  return amount.toString();
}

/**
 * API Service for FaraidhCalc backend integration
 */
@Injectable({
  providedIn: 'root',
})
export class FaraidhApiService {
  private readonly http = inject(HttpClient);
  private readonly apiUrl = '/api/v1';
  private readonly timeoutMs = 30000; // 30 second timeout

  /**
   * Calculate inheritance distribution
   * POST /api/v1/calculate
   */
  calculate(request: CalculationRequest): Observable<CalculationResponse> {
    return this.http.post<CalculationResponse>(`${this.apiUrl}/calculate`, request).pipe(
      timeout(this.timeoutMs),
      catchError((error) => this.handleError(error))
    );
  }

  /**
   * Calculate from UI data format (convenience method)
   */
  calculateFromUi(estate: UiEstateData, data: { heirs?: UiHeirInput[], individual_heirs?: any[] }): Observable<CalculationResponse> {
    // Support both legacy (heirs) and new (individual_heirs) formats
    const request: CalculationRequest = {
      estate_amount: formatAmount(estate.estate_amount),
      debt: formatAmount(estate.debt || 0),
      will_amount: formatAmount(estate.will_amount || 0),
    };

    // Use individual_heirs if provided, otherwise fall back to legacy heirs format
    if (data.individual_heirs && data.individual_heirs.length > 0) {
      request.individual_heirs = data.individual_heirs;
    } else if (data.heirs && data.heirs.length > 0) {
      request.heirs = data.heirs.map(h => ({
        heir_type: mapUiHeirTypeToBackend(h.type) as any,
        count: h.count,
      }));
    }

    return this.calculate(request);
  }

  /**
   * Get calculation by ID
   * GET /api/v1/calculations/:id
   */
  getCalculation(id: string): Observable<CalculationDetailResponse> {
    return this.http.get<CalculationDetailResponse>(`${this.apiUrl}/calculations/${id}`).pipe(
      timeout(this.timeoutMs),
      catchError((error) => this.handleError(error))
    );
  }

  /**
   * List calculations with pagination
   * GET /api/v1/calculations?page=1&limit=10
   */
  getCalculations(
    page: number = 1,
    limit: number = 10
  ): Observable<CalculationsListResponse> {
    const params = new HttpParams()
      .set('page', page.toString())
      .set('limit', limit.toString());

    return this.http.get<CalculationsListResponse>(`${this.apiUrl}/calculations`, { params }).pipe(
      timeout(this.timeoutMs),
      catchError((error) => this.handleError(error))
    );
  }

  /**
   * Delete a calculation
   * DELETE /api/v1/calculations/:id
   */
  deleteCalculation(id: string): Observable<void> {
    return this.http.delete<void>(`${this.apiUrl}/calculations/${id}`).pipe(
      timeout(this.timeoutMs),
      catchError((error) => this.handleError(error))
    );
  }

  /**
   * Health check
   * GET /api/health
   */
  healthCheck(): Observable<HealthResponse> {
    return this.http.get<HealthResponse>(`${this.apiUrl}/health`).pipe(
      timeout(this.timeoutMs),
      catchError((error) => this.handleError(error))
    );
  }

  /**
   * Export calculation as JSON (returns Blob)
   * Note: PDF export endpoint not yet implemented in backend
   */
  exportCalculationAsJson(id: string): Observable<Blob> {
    return this.getCalculation(id).pipe(
      map(response => {
        const json = JSON.stringify(response, null, 2);
        return new Blob([json], { type: 'application/json' });
      }),
      catchError((error) => this.handleError(error))
    );
  }

  /**
   * Export calculation as CSV
   */
  exportCalculationAsCsv(id: string): Observable<Blob> {
    return this.getCalculation(id).pipe(
      map(response => {
        const headers = ['Heir Type', 'Count', 'Fraction', 'Percentage', 'Amount', 'Explanation'];
        const rows = response.heirs.map(h => [
          h.heir_type,
          h.count.toString(),
          h.fraction.display,
          h.percentage,
          h.amount,
          h.explanation,
        ]);

        const csvContent = [
          headers.join(','),
          ...rows.map(row => row.map(cell => `"${cell}"`).join(','))
        ].join('\n');

        return new Blob([csvContent], { type: 'text/csv' });
      }),
      catchError((error) => this.handleError(error))
    );
  }

  /**
   * Handle API errors
   */
  private handleError(error: any): Observable<never> {
    console.error('API Error:', error);

    // Network error (no response)
    if (!error.error) {
      const errorResponse: ErrorResponse = {
        code: 'NETWORK_ERROR',
        message: 'Unable to connect to the server. Please check your internet connection.',
      };
      return throwError(() => errorResponse);
    }

    // HTTP error with response
    if (error.error instanceof ProgressEvent) {
      const errorResponse: ErrorResponse = {
        code: 'NETWORK_ERROR',
        message: 'Network request failed. Please try again.',
      };
      return throwError(() => errorResponse);
    }

    // Backend error response
    const errorResponse: ErrorResponse = {
      code: error.error?.code || error.status?.toString() || 'UNKNOWN_ERROR',
      message: error.error?.message || error.message || 'An unexpected error occurred',
      errors: error.error?.errors,
      request_id: error.error?.request_id,
      timestamp: error.error?.timestamp,
    };

    return throwError(() => errorResponse);
  }
}
