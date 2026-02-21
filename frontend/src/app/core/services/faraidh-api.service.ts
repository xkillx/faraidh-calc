import { Injectable } from '@angular/core';
import { HttpClient, HttpParams, HttpResponse } from '@angular/common/http';
import { Observable, throwError } from 'rxjs';
import { catchError, map } from 'rxjs/operators';
import {
  CalculationRequest,
  CalculationResponse,
  CalculationsListResponse,
  ErrorResponse,
} from '../models/calculator.models';

@Injectable({
  providedIn: 'root',
})
export class FaraidhApiService {
  private readonly apiUrl = '/api/v1';

  constructor(private http: HttpClient) {}

  calculate(request: CalculationRequest): Observable<CalculationResponse> {
    return this.http.post<CalculationResponse>(`${this.apiUrl}/calculate`, request).pipe(
      catchError((error) => this.handleError(error))
    );
  }

  getCalculation(id: string): Observable<CalculationResponse> {
    return this.http.get<CalculationResponse>(`${this.apiUrl}/calculations/${id}`).pipe(
      catchError((error) => this.handleError(error))
    );
  }

  getCalculations(
    page: number = 1,
    limit: number = 10
  ): Observable<CalculationsListResponse> {
    const params = new HttpParams().set('page', page.toString()).set('limit', limit.toString());

    return this.http.get<CalculationsListResponse>(`${this.apiUrl}/calculations`, { params }).pipe(
      catchError((error) => this.handleError(error))
    );
  }

  deleteCalculation(id: string): Observable<void> {
    return this.http.delete<void>(`${this.apiUrl}/calculations/${id}`).pipe(
      catchError((error) => this.handleError(error))
    );
  }

  exportCalculation(id: string, format: 'pdf' | 'json' = 'pdf'): Observable<Blob> {
    return this.http
      .post(`${this.apiUrl}/export/${id}`, { format }, {
        responseType: 'blob',
      })
      .pipe(catchError((error) => this.handleError(error)));
  }

  healthCheck(): Observable<{ status: string; version?: string }> {
    return this.http.get<{ status: string; version?: string }>(`${this.apiUrl}/health`).pipe(
      catchError((error) => this.handleError(error))
    );
  }

  private handleError(error: any): Observable<never> {
    console.error('API Error:', error);

    const errorResponse: ErrorResponse = {
      error: error.error?.error || 'Unknown Error',
      message: error.error?.message || error.message || 'An unexpected error occurred',
      details: error.error?.details,
    };

    return throwError(() => errorResponse);
  }
}
