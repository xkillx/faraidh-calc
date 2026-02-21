import { inject } from '@angular/core';
import {
  HttpRequest,
  HttpHandler,
  HttpEvent,
  HttpInterceptor,
  HttpInterceptorFn,
  HttpErrorResponse,
} from '@angular/common/http';
import { Observable, throwError, timer } from 'rxjs';
import { catchError, retry, finalize } from 'rxjs/operators';
import { ErrorResponse } from '../models/calculator.models';

/**
 * HTTP Error Interceptor
 * Handles API errors, retries failed requests, and formats error responses
 */
export const httpErrorInterceptor: HttpInterceptorFn = (req, next) => {
  const retryCount = 2;
  const retryDelay = 1000;

  return next(req).pipe(
    retry({
      count: retryCount,
      delay: (error) => {
        // Don't retry on 4xx errors (client errors)
        if (error.status >= 400 && error.status < 500) {
          throw error;
        }
        // Retry on 5xx errors and network errors
        return timer(retryDelay);
      },
    }),
    catchError((error: HttpErrorResponse) => {
      console.error('HTTP Error:', error);

      const errorResponse: ErrorResponse = {
        code: error.status?.toString() || 'NETWORK_ERROR',
        message: getErrorMessage(error),
        errors: error.error?.errors,
        request_id: error.error?.request_id,
        timestamp: error.error?.timestamp || new Date().toISOString(),
      };

      return throwError(() => errorResponse);
    })
  );
};

/**
 * Get user-friendly error message from HTTP error
 */
function getErrorMessage(error: HttpErrorResponse): string {
  // Network error
  if (error.status === 0) {
    return 'Unable to connect to the server. Please check your internet connection.';
  }

  // Backend validation error
  if (error.status === 400) {
    return error.error?.message || 'Invalid input. Please check your data and try again.';
  }

  // Unauthorized
  if (error.status === 401) {
    return 'You are not authorized to perform this action.';
  }

  // Not found
  if (error.status === 404) {
    return 'The requested resource was not found.';
  }

  // Unprocessable entity
  if (error.status === 422) {
    return error.error?.message || 'The request could not be processed.';
  }

  // Server error
  if (error.status >= 500) {
    return 'Server error. Please try again later.';
  }

  // Default error
  return error.error?.message || error.message || 'An unexpected error occurred.';
}
