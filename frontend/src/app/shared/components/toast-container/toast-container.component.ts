import { Component, inject, OnDestroy, effect } from '@angular/core';
import { CommonModule } from '@angular/common';
import { RouterOutlet } from '@angular/router';
import { TranslateModule } from '@ngx-translate/core';
import { ToastNotificationService, Toast, TOAST_CONFIG } from '../../../core/services/toast-notification.service';

@Component({
  selector: 'app-toast-container',
  standalone: true,
  imports: [CommonModule, TranslateModule],
  template: `
    <div
      [class]="containerClasses()"
      [attr.aria-live]="'polite'"
      [attr.aria-atomic]="'true'"
    >
      @for (toast of currentToasts; track toast.id) {
        <div
          [class]="getToastClasses(toast.type)"
          role="alert"
          [attr.data-toast-id]="toast.id"
        >
          <div class="flex items-start">
            <span class="flex-shrink-0 text-lg">{{ getIcon(toast.type) }}</span>
            <div class="ml-3 flex-1">
              <p class="text-sm font-medium">{{ toast.message | translate }}</p>
            </div>
            @if (toast.dismissible !== false) {
              <button
                type="button"
                (click)="dismiss(toast.id)"
                class="ml-auto flex-shrink-0 rounded-lg p-1.5 hover:bg-black/10 focus:outline-none focus:ring-2 focus:ring-white"
                [attr.aria-label]="'Close notification'"
              >
                <svg class="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke-width="2" stroke="currentColor">
                  <path stroke-linecap="round" stroke-linejoin="round" d="M6 18L18 6M6 6l12 12" />
                </svg>
              </button>
            }
          </div>
        </div>
      }
    </div>
  `,
  styles: [`
    :host {
      display: block;
      pointer-events: none;
      z-index: 9999;
    }

    .toast-container {
      position: fixed;
      display: flex;
      flex-direction: column;
      gap: 0.5rem;
      padding: 1rem;
      pointer-events: none;
      max-width: 420px;
      width: 100%;
    }

    .toast-container.top-right {
      top: 0;
      right: 0;
    }

    .toast-container.top-left {
      top: 0;
      left: 0;
    }

    .toast-container.bottom-right {
      bottom: 0;
      right: 0;
    }

    .toast-container.bottom-left {
      bottom: 0;
      left: 0;
    }

    .toast-container.top-center {
      top: 0;
      left: 50%;
      transform: translateX(-50%);
    }

    .toast-container.bottom-center {
      bottom: 0;
      left: 50%;
      transform: translateX(-50%);
    }

    .toast {
      pointer-events: auto;
      display: flex;
      flex-direction: column;
      padding: 1rem;
      border-radius: 0.5rem;
      box-shadow: 0 4px 6px -1px rgb(0 0 0 / 0.1), 0 2px 4px -2px rgb(0 0 0 / 0.1);
      animation: slideIn 0.3s ease-out;
      transition: all 0.3s ease;
    }

    @keyframes slideIn {
      from {
        opacity: 0;
        transform: translateY(-1rem);
      }
      to {
        opacity: 1;
        transform: translateY(0);
      }
    }

    .toast.success {
      background-color: rgb(34 197 94);
      color: white;
    }

    .toast.error {
      background-color: rgb(239 68 68);
      color: white;
    }

    .toast.warning {
      background-color: rgb(251 191 36);
      color: rgb(120 53 15);
    }

    .toast.info {
      background-color: rgb(59 130 246);
      color: white;
    }
  `]
})
export class ToastContainerComponent {
  private readonly toastService = inject(ToastNotificationService);

  protected toasts = this.toastService['toastsSubject'].asObservable();
  protected currentToasts: Toast[] = [];

  constructor() {
    this.toastService.toasts$.subscribe(toasts => {
      this.currentToasts = toasts.slice(-TOAST_CONFIG.maxToasts);
    });
  }

  protected containerClasses(): string {
    return `toast-container ${TOAST_CONFIG.position}`;
  }

  protected getToastClasses(type: string): string {
    return `toast ${type}`;
  }

  protected getIcon(type: string): string {
    const icons: Record<string, string> = {
      success: '✓',
      error: '✕',
      warning: '⚠',
      info: 'ℹ',
    };
    return icons[type] || 'ℹ';
  }

  protected dismiss(id: string): void {
    this.toastService.dismiss(id);
  }
}
