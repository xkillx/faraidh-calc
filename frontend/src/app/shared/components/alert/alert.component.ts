import { Component, input, output } from '@angular/core';
import { NgClass } from '@angular/common';

type AlertType = 'success' | 'warning' | 'error' | 'info';

@Component({
  selector: 'app-alert',
  standalone: true,
  imports: [NgClass],
  template: `
    <div [ngClass]="alertClasses">
      <div class="flex items-start gap-3">
        <span class="flex-shrink-0">{{ icon }}</span>
        <div class="flex-1">
          @if (title()) {
            <h4 class="font-semibold">{{ title() }}</h4>
          }
          <p [class.!mt-1]="title()">{{ message() }}</p>
        </div>
        @if (dismissible()) {
          <button
            (click)="close.emit()"
            class="flex-shrink-0 text-gray-400 hover:text-gray-600 transition-colors"
          >
            <svg class="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
            </svg>
          </button>
        }
      </div>
    </div>
  `,
})
export class AlertComponent {
  type = input<AlertType>('info');
  title = input('');
  message = input.required<string>();
  dismissible = input(false);
  close = output<void>();

  protected alertClasses = '';
  protected icon = '';

  ngOnInit() {
    const baseClasses = 'rounded-lg border p-4';
    const typeClasses: Record<AlertType, string> = {
      success: 'border-success-500 bg-green-50 text-success-500',
      warning: 'border-warning-500 bg-yellow-50 text-warning-500',
      error: 'border-error-500 bg-red-50 text-error-500',
      info: 'border-info-500 bg-blue-50 text-info-500',
    };

    const icons: Record<AlertType, string> = {
      success: '✓',
      warning: '⚠',
      error: '✕',
      info: 'ℹ',
    };

    this.alertClasses = `${baseClasses} ${typeClasses[this.type()]}`;
    this.icon = icons[this.type()];
  }
}
