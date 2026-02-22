import { Component, inject, OnInit } from '@angular/core';
import { CommonModule } from '@angular/common';
import { Router } from '@angular/router';
import { Observable, combineLatest, map } from 'rxjs';

import { CalculatorStateService, CalculationSummary } from '../../core';
import { CardComponent, LoadingComponent } from '../../shared/components';

interface HistoryState {
  history: CalculationSummary[];
  pagination: { page: number; limit: number; total: number; totalPages: number };
  isLoading: boolean;
}

@Component({
  selector: 'app-history-page',
  standalone: true,
  imports: [CommonModule, CardComponent, LoadingComponent],
  template: `
    <div class="max-w-7xl mx-auto">
      <div class="mb-6 flex items-center justify-between">
        <div>
          <h1 class="text-2xl font-semibold text-gray-900">Calculation History</h1>
          <p class="text-sm text-gray-500 mt-1">View your previous inheritance calculations</p>
        </div>
        <button
          (click)="refreshHistory()"
          [disabled]="isLoadingHistory$ | async"
          class="px-4 py-2 text-sm border border-gray-300 rounded-lg hover:bg-gray-50 transition-colors disabled:opacity-50"
        >
          🔄 Refresh
        </button>
      </div>

      @if (state$ | async; as state) {
        @if (state.isLoading && state.history.length === 0) {
          <app-card>
            <app-loading message="Loading calculation history..." />
          </app-card>
        } @else if (state.history.length === 0) {
          <app-card>
            <div class="text-center py-12">
              <p class="text-gray-500 mb-4">No calculations found</p>
              <button
                (click)="goToCalculator()"
                class="px-4 py-2 text-sm bg-primary-800 text-white rounded-lg hover:bg-primary-700 transition-colors"
              >
                Start New Calculation
              </button>
            </div>
          </app-card>
        } @else {
          <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
            @for (item of state.history; track item.id) {
              <div class="bg-white border border-gray-200 rounded-lg p-4 hover:shadow-md transition-shadow">
                <div class="flex items-start justify-between mb-3">
                  <div>
                    <h3 class="font-medium text-gray-900">
                      {{ formatCurrency(item.net_estate) }}
                    </h3>
                    <p class="text-xs text-gray-500 mt-1">
                      {{ formatDate(item.created_at) }}
                    </p>
                  </div>
                  <span
                    [class]="getStatusClass(item.status)"
                    class="px-2 py-1 text-xs rounded-full"
                  >
                    {{ formatStatus(item.status) }}
                  </span>
                </div>

                <div class="flex items-center justify-between text-sm text-gray-600 mb-4">
                  <span>👥 {{ item.heir_count }} heir{{ item.heir_count !== 1 ? 's' : '' }}</span>
                </div>

                <div class="flex gap-2">
                  <button
                    (click)="viewCalculation(item.id)"
                    class="flex-1 px-3 py-1.5 text-xs bg-primary-800 text-white rounded hover:bg-primary-700 transition-colors"
                  >
                    View
                  </button>
                  <button
                    (click)="exportCalculation(item.id)"
                    class="px-3 py-1.5 text-xs border border-gray-300 rounded hover:bg-gray-50 transition-colors"
                    title="Export as JSON"
                  >
                    📄
                  </button>
                  <button
                    (click)="deleteCalculation(item.id)"
                    [disabled]="isDeleting(item.id)"
                    class="px-3 py-1.5 text-xs border border-red-300 text-red-600 rounded hover:bg-red-50 transition-colors disabled:opacity-50"
                    title="Delete"
                  >
                    🗑️
                  </button>
                </div>
              </div>
            }
          </div>

          <!-- Pagination -->
          @if (state.pagination.totalPages > 1) {
            <div class="mt-6 flex items-center justify-center gap-2">
              <button
                (click)="goToPage(state.pagination.page - 1, state.pagination.totalPages)"
                [disabled]="state.pagination.page === 1"
                class="px-3 py-1.5 text-sm border border-gray-300 rounded-lg hover:bg-gray-50 disabled:opacity-50 disabled:cursor-not-allowed"
              >
                Previous
              </button>
              <span class="text-sm text-gray-600">
                Page {{ state.pagination.page }} of {{ state.pagination.totalPages }}
              </span>
              <button
                (click)="goToPage(state.pagination.page + 1, state.pagination.totalPages)"
                [disabled]="state.pagination.page === state.pagination.totalPages"
                class="px-3 py-1.5 text-sm border border-gray-300 rounded-lg hover:bg-gray-50 disabled:opacity-50 disabled:cursor-not-allowed"
              >
                Next
              </button>
            </div>
          }
        }
      }
    </div>
  `,
  styles: [`
    :host {
      display: block;
    }
  `]
})
export class HistoryPageComponent implements OnInit {
  private readonly stateService = inject(CalculatorStateService);
  private readonly router = inject(Router);

  // Observable streams
  readonly history$ = this.stateService.history$;
  readonly pagination$ = this.stateService.pagination$;
  readonly isLoadingHistory$ = this.stateService.isLoadingHistory$;

  // Combined state observable
  readonly state$: Observable<HistoryState> = combineLatest([
    this.history$,
    this.pagination$,
    this.isLoadingHistory$
  ]).pipe(
    map(([history, pagination, isLoading]) => ({
      history,
      pagination,
      isLoading
    }))
  );

  ngOnInit(): void {
    // Load initial history when component initializes
    this.loadHistory(1);
  }

  isDeleting(id: string): boolean {
    return this.stateService.isLoading().deleting === id;
  }

  loadHistory(page: number = 1): void {
    this.stateService.loadHistory(page, 10).subscribe({
      error: (err: any) => {
        console.error('Failed to load history:', err);
      }
    });
  }

  refreshHistory(): void {
    this.pagination$.subscribe(pagination => {
      this.loadHistory(pagination.page);
    });
  }

  viewCalculation(id: string): void {
    this.stateService.loadCalculation(id).subscribe({
      next: () => {
        this.router.navigate(['/calculator']);
      },
      error: (err: any) => {
        console.error('Failed to load calculation:', err);
      }
    });
  }

  deleteCalculation(id: string): void {
    if (!confirm('Are you sure you want to delete this calculation?')) {
      return;
    }

    this.stateService.deleteCalculation(id).subscribe({
      next: () => {
        // History is automatically refreshed after deletion
      },
      error: (err: any) => {
        console.error('Failed to delete calculation:', err);
      }
    });
  }

  exportCalculation(id: string): void {
    this.stateService.exportCalculationAsJson(id).subscribe({
      next: (blob: Blob) => {
        this.downloadBlob(blob, `faraidh-calculation-${id}.json`, 'application/json');
      },
      error: (err: any) => {
        console.error('Failed to export calculation:', err);
      }
    });
  }

  goToPage(page: number, totalPages: number): void {
    if (page < 1 || page > totalPages) {
      return;
    }
    this.loadHistory(page);
  }

  goToCalculator(): void {
    this.router.navigate(['/calculator']);
  }

  private downloadBlob(blob: Blob, filename: string, mimeType: string): void {
    const url = window.URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = filename;
    a.type = mimeType;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    window.URL.revokeObjectURL(url);
  }

  formatCurrency(amountStr: string): string {
    const amount = parseFloat(amountStr) || 0;
    return new Intl.NumberFormat('id-ID', {
      style: 'currency',
      currency: 'IDR',
      minimumFractionDigits: 0,
      maximumFractionDigits: 0,
    }).format(amount);
  }

  formatDate(dateStr: string): string {
    const date = new Date(dateStr);
    return new Intl.DateTimeFormat('id-ID', {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
    }).format(date);
  }

  formatStatus(status: string): string {
    return status.charAt(0).toUpperCase() + status.slice(1);
  }

  getStatusClass(status: string): string {
    switch (status) {
      case 'completed':
        return 'bg-green-100 text-green-700';
      case 'pending':
        return 'bg-yellow-100 text-yellow-700';
      case 'failed':
        return 'bg-red-100 text-red-700';
      default:
        return 'bg-gray-100 text-gray-700';
    }
  }
}
