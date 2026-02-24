import { Injectable, inject } from '@angular/core';
import { Observable, BehaviorSubject, Subject, timer, of } from 'rxjs';
import { filter, tap, switchMap, delay } from 'rxjs/operators';
import { ComponentRef, EnvironmentInjector, runInInjectionContext } from '@angular/core';

/**
 * Toast notification types
 */
export type ToastType = 'success' | 'error' | 'warning' | 'info';

/**
 * Toast notification interface
 */
export interface Toast {
  id: string;
  type: ToastType;
  message: string;
  duration?: number; // in milliseconds, 0 for no auto-dismiss
  dismissible?: boolean;
  timestamp: Date;
}

/**
 * Toast notification service
 * Manages toast notifications for the application
 */
@Injectable({
  providedIn: 'root',
})
export class ToastNotificationService {
  private readonly toastsSubject = new BehaviorSubject<Toast[]>([]);
  readonly toasts$ = this.toastsSubject.asObservable();

  private readonly toastDismissSubject = new Subject<string>();
  private currentId = 0;

  constructor() {
    // Handle toast dismissals
    this.toastDismissSubject.pipe(
      switchMap(id => this.removeToast(id))
    ).subscribe();
  }

  /**
   * Show a success toast
   */
  success(message: string, duration: number = 5000): void {
    this.addToast({
      type: 'success',
      message,
      duration,
      dismissible: true,
    });
  }

  /**
   * Show an error toast
   */
  error(message: string, duration: number = 8000): void {
    this.addToast({
      type: 'error',
      message,
      duration,
      dismissible: true,
    });
  }

  /**
   * Show a warning toast
   */
  warning(message: string, duration: number = 6000): void {
    this.addToast({
      type: 'warning',
      message,
      duration,
      dismissible: true,
    });
  }

  /**
   * Show an info toast
   */
  info(message: string, duration: number = 5000): void {
    this.addToast({
      type: 'info',
      message,
      duration,
      dismissible: true,
    });
  }

  /**
   * Show a success toast with translation key
   */
  successKey(key: string, duration: number = 5000): void {
    // This will be resolved by the toast container component
    this.success(key, duration);
  }

  /**
   * Show an error toast with translation key
   */
  errorKey(key: string, duration: number = 8000): void {
    // This will be resolved by the toast container component
    this.error(key, duration);
  }

  /**
   * Add a new toast notification
   */
  private addToast(partial: Omit<Toast, 'id' | 'timestamp'>): void {
    const toast: Toast = {
      id: `toast-${++this.currentId}`,
      timestamp: new Date(),
      ...partial,
    };

    const currentToasts = this.toastsSubject.value;
    this.toastsSubject.next([...currentToasts, toast]);

    // Auto-dismiss if duration is set
    if (toast.duration && toast.duration > 0) {
      timer(toast.duration).subscribe(() => {
        this.dismiss(toast.id);
      });
    }
  }

  /**
   * Dismiss a toast by ID
   */
  dismiss(id: string): void {
    this.toastDismissSubject.next(id);
  }

  /**
   * Dismiss all toasts
   */
  dismissAll(): void {
    this.toastsSubject.next([]);
  }

  /**
   * Remove a toast from the list
   */
  private removeToast(id: string): Observable<void> {
    const currentToasts = this.toastsSubject.value;
    const filtered = currentToasts.filter(t => t.id !== id);
    this.toastsSubject.next(filtered);
    return of(void 0);
  }

  /**
   * Get current toasts
   */
  getToasts(): Toast[] {
    return this.toastsSubject.value;
  }
}

/**
 * Toast container component for displaying notifications
 * This would be used in a dedicated toast container component
 */
export const TOAST_CONFIG = {
  maxToasts: 5,
  defaultDuration: 5000,
  position: 'top-right' as const, // top-right, top-left, bottom-right, bottom-left, top-center, bottom-center
};
