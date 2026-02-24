import { Injectable, inject, DestroyRef } from '@angular/core';
import { BehaviorSubject, Observable, combineLatest, of, throwError } from 'rxjs';
import { map, tap, catchError, switchMap, shareReplay } from 'rxjs/operators';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';

import {
  CalculationResponse,
  CalculationDetailResponse,
  CalculationsListResponse,
  CalculationSummary,
  ErrorResponse,
  UiEstateData,
  UiHeirInput,
} from '../models/calculator.models';
import { FaraidhApiService } from './faraidh-api.service';

/**
 * Loading state for different operations
 */
export interface LoadingState {
  calculating: boolean;
  loadingHistory: boolean;
  loadingDetail: boolean;
  deleting: string | null; // calculation ID being deleted
}

/**
 * Calculator state management service
 * Manages all state related to calculations and history
 */
@Injectable({
  providedIn: 'root',
})
export class CalculatorStateService {
  private readonly apiService = inject(FaraidhApiService);
  private readonly destroyRef = inject(DestroyRef);

  // Current calculation state
  private readonly currentCalculationSubject = new BehaviorSubject<CalculationResponse | null>(null);
  readonly currentCalculation$ = this.currentCalculationSubject.asObservable();

  // Calculation history state
  private readonly historySubject = new BehaviorSubject<CalculationSummary[]>([]);
  readonly history$ = this.historySubject.asObservable();

  // Pagination state
  private readonly paginationSubject = new BehaviorSubject<{ page: number; limit: number; total: number; totalPages: number }>({
    page: 1,
    limit: 10,
    total: 0,
    totalPages: 0,
  });
  readonly pagination$ = this.paginationSubject.asObservable();

  // Loading state
  private readonly loadingSubject = new BehaviorSubject<LoadingState>({
    calculating: false,
    loadingHistory: false,
    loadingDetail: false,
    deleting: null,
  });
  readonly loading$ = this.loadingSubject.asObservable();

  // Error state
  private readonly errorSubject = new BehaviorSubject<ErrorResponse | null>(null);
  readonly error$ = this.errorSubject.asObservable();

  // Success message state
  private readonly successSubject = new BehaviorSubject<string | null>(null);
  readonly success$ = this.successSubject.asObservable();

  /**
   * Computed state for convenience
   */
  readonly isCalculating$ = this.loading$.pipe(map(l => l.calculating));
  readonly isLoadingHistory$ = this.loading$.pipe(map(l => l.loadingHistory));
  readonly hasError$ = this.error$.pipe(map(e => e !== null));

  constructor() {
    // Load history on initialization
    this.loadHistory();
  }

  // ============ ACTIONS ============

  /**
   * Perform a new calculation
   */
  calculate(estate: UiEstateData, data: { heirs?: UiHeirInput[], individual_heirs?: any[] }): Observable<CalculationResponse> {
    this.setLoading('calculating', true);
    this.clearError();
    this.clearSuccess();

    return this.apiService.calculateFromUi(estate, data).pipe(
      tap(response => {
        this.currentCalculationSubject.next(response);
        this.setLoading('calculating', false);
        this.setSuccess('Calculation completed successfully!');
        // Refresh history to include new calculation
        this.loadHistory();
      }),
      catchError((error: ErrorResponse) => {
        this.setLoading('calculating', false);
        this.setError(error);
        return throwError(() => error);
      })
    );
  }

  /**
   * Load calculation history
   */
  loadHistory(page: number = 1, limit: number = 10): Observable<CalculationsListResponse> {
    this.setLoading('loadingHistory', true);
    this.clearError();

    return this.apiService.getCalculations(page, limit).pipe(
      tap(response => {
        this.historySubject.next(response.calculations);
        this.paginationSubject.next({
          page: response.pagination.page,
          limit: response.pagination.limit,
          total: response.pagination.total,
          totalPages: response.pagination.total_pages,
        });
        this.setLoading('loadingHistory', false);
      }),
      catchError((error: ErrorResponse) => {
        this.setLoading('loadingHistory', false);
        this.setError(error);
        return throwError(() => error);
      })
    );
  }

  /**
   * Load calculation detail by ID
   */
  loadCalculation(id: string): Observable<CalculationDetailResponse> {
    this.setLoading('loadingDetail', true);
    this.clearError();

    return this.apiService.getCalculation(id).pipe(
      tap(response => {
        // Convert detail response to calculation response format
        const calculationResponse: CalculationResponse = {
          id: response.id,
          estate: response.estate,
          heirs: response.heirs,
          status: response.status,
          has_aul: false, // Not in detail response
          warnings: response.warnings,
          created_at: response.created_at,
        };
        this.currentCalculationSubject.next(calculationResponse);
        this.setLoading('loadingDetail', false);
      }),
      catchError((error: ErrorResponse) => {
        this.setLoading('loadingDetail', false);
        this.setError(error);
        return throwError(() => error);
      })
    );
  }

  /**
   * Delete a calculation
   */
  deleteCalculation(id: string): Observable<void> {
    this.setLoading('deleting', id);
    this.clearError();

    return this.apiService.deleteCalculation(id).pipe(
      tap(() => {
        // Remove from history
        const currentHistory = this.historySubject.value;
        this.historySubject.next(currentHistory.filter(c => c.id !== id));
        this.setLoading('deleting', null);
        this.setSuccess('Calculation deleted successfully!');
        // Refresh history
        this.loadHistory();
      }),
      catchError((error: ErrorResponse) => {
        this.setLoading('deleting', null);
        this.setError(error);
        return throwError(() => error);
      })
    );
  }

  /**
   * Reset current calculation
   */
  resetCalculation(): void {
    this.currentCalculationSubject.next(null);
    this.clearError();
    this.clearSuccess();
  }

  /**
   * Clear error state
   */
  clearError(): void {
    this.errorSubject.next(null);
  }

  /**
   * Clear success message
   */
  clearSuccess(): void {
    this.successSubject.next(null);
  }

  /**
   * Export calculation as JSON
   */
  exportCalculationAsJson(id: string): Observable<Blob> {
    this.clearError();
    return this.apiService.exportCalculationAsJson(id).pipe(
      tap(() => {
        this.setSuccess('JSON export completed successfully!');
      }),
      catchError((error: ErrorResponse) => {
        this.setError(error);
        return throwError(() => error);
      })
    );
  }

  /**
   * Export calculation as CSV
   */
  exportCalculationAsCsv(id: string): Observable<Blob> {
    this.clearError();
    return this.apiService.exportCalculationAsCsv(id).pipe(
      tap(() => {
        this.setSuccess('CSV export completed successfully!');
      }),
      catchError((error: ErrorResponse) => {
        this.setError(error);
        return throwError(() => error);
      })
    );
  }

  // ============ STATE SETTERS ============

  private setError(error: ErrorResponse): void {
    this.errorSubject.next(error);
  }

  private setSuccess(message: string): void {
    this.successSubject.next(message);
  }

  private setLoading(key: keyof LoadingState, value: any): void {
    const current = this.loadingSubject.value;
    this.loadingSubject.next({ ...current, [key]: value });
  }

  // ============ GETTERS ============

  getCurrentCalculation(): CalculationResponse | null {
    return this.currentCalculationSubject.value;
  }

  getHistory(): CalculationSummary[] {
    return this.historySubject.value;
  }

  getPagination() {
    return { ...this.paginationSubject.value };
  }

  isLoading(): LoadingState {
    return this.loadingSubject.value;
  }

  getError(): ErrorResponse | null {
    return this.errorSubject.value;
  }

  getSuccess(): string | null {
    return this.successSubject.value;
  }
}
