import { Component, inject, OnInit } from '@angular/core';
import { CommonModule } from '@angular/common';
import { Router } from '@angular/router';
import { Observable, combineLatest, map, take } from 'rxjs';
import { TranslateModule, TranslateService } from '@ngx-translate/core';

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
  imports: [CommonModule, CardComponent, LoadingComponent, TranslateModule],
  template: `
    <div class="mx-auto max-w-7xl space-y-6">
      <div class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm sm:p-6">
        <div class="flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
          <div>
            <p class="text-xs font-semibold uppercase tracking-[0.18em] text-slate-400">{{ 'history.title' | translate }}</p>
            <h1 class="mt-1 text-3xl font-semibold text-slate-800">{{ 'history.page' | translate }}</h1>
            <p class="mt-1 text-sm text-slate-500">{{ 'history.subtitle' | translate }}</p>
          </div>
          <button
            (click)="refreshHistory()"
            [disabled]="isLoadingHistory$ | async"
            class="inline-flex items-center justify-center gap-2 rounded-xl border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 transition-colors hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-50"
          >
            <span>↻</span>
            <span>{{ 'history.refreshButton' | translate }}</span>
          </button>
        </div>
      </div>

      @if (state$ | async; as state) {
        <div class="grid gap-3 sm:grid-cols-3">
          <div class="rounded-xl border border-slate-200 bg-white px-4 py-3 shadow-sm">
            <p class="text-xs font-medium uppercase tracking-wide text-slate-400">{{ 'history.stats.totalHistory' | translate }}</p>
            <p class="mt-1 text-2xl font-semibold text-slate-800">{{ state.pagination.total }}</p>
          </div>
          <div class="rounded-xl border border-slate-200 bg-white px-4 py-3 shadow-sm">
            <p class="text-xs font-medium uppercase tracking-wide text-slate-400">{{ 'history.stats.currentPage' | translate }}</p>
            <p class="mt-1 text-2xl font-semibold text-slate-800">{{ state.pagination.page }} / {{ state.pagination.totalPages }}</p>
          </div>
          <div class="rounded-xl border border-slate-200 bg-white px-4 py-3 shadow-sm">
            <p class="text-xs font-medium uppercase tracking-wide text-slate-400">{{ 'history.stats.perPage' | translate }}</p>
            <p class="mt-1 text-2xl font-semibold text-slate-800">{{ state.pagination.limit }}</p>
          </div>
        </div>

        @if (state.isLoading && state.history.length === 0) {
          <app-card customClass="p-8">
            <app-loading [message]="'history.loading' | translate" />
          </app-card>
        } @else if (state.history.length === 0) {
          <app-card customClass="p-8">
            <div class="py-10 text-center">
              <p class="text-base font-medium text-slate-700">{{ 'history.noHistory.title' | translate }}</p>
              <p class="mt-1 text-sm text-slate-500">{{ 'history.noHistory.description' | translate }}</p>
              <button
                (click)="goToCalculator()"
                class="mt-5 inline-flex items-center justify-center rounded-xl bg-primary-800 px-4 py-2 text-sm font-medium text-white transition-colors hover:bg-primary-700"
              >
                {{ 'history.noHistory.button' | translate }}
              </button>
            </div>
          </app-card>
        } @else {
          <div class="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3">
            @for (item of state.history; track item.id) {
              <article class="group rounded-xl border border-slate-200 bg-white p-4 shadow-sm transition-all hover:-translate-y-0.5 hover:shadow-md">
                <div class="mb-4 flex items-start justify-between gap-3">
                  <div class="min-w-0">
                    <h3 class="truncate text-2xl font-semibold text-slate-800">
                      {{ formatCurrency(item.net_estate) }}
                    </h3>
                    <p class="mt-1 text-xs text-slate-500">
                      {{ formatDate(item.created_at) }}
                    </p>
                  </div>
                  <span
                    [class]="getStatusClass(item.status)"
                    class="shrink-0 rounded-full px-2.5 py-1 text-xs font-semibold"
                  >
                    {{ formatStatus(item.status) }}
                  </span>
                </div>

                <div class="mb-4 flex items-center justify-between rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 text-sm text-slate-600">
                  <span class="font-medium">{{ 'history.item.heirCount' | translate }}</span>
                  <span class="font-semibold text-slate-700">{{ item.heir_count }} {{ 'history.item.people' | translate }}</span>
                </div>

                <div class="flex gap-2">
                  <button
                    (click)="viewCalculation(item.id)"
                    class="flex-1 rounded-lg bg-primary-800 px-3 py-2 text-xs font-semibold text-white transition-colors hover:bg-primary-700"
                  >
                    {{ 'history.buttons.view' | translate }}
                  </button>
                  <button
                    (click)="exportCalculation(item.id)"
                    class="rounded-lg border border-slate-300 px-3 py-2 text-xs font-semibold text-slate-600 transition-colors hover:bg-slate-50"
                    [title]="'history.buttons.exportTitle' | translate"
                  >
                    {{ 'history.buttons.export' | translate }}
                  </button>
                  <button
                    (click)="deleteCalculation(item.id)"
                    [disabled]="isDeleting(item.id)"
                    class="rounded-lg border border-error-500/40 px-3 py-2 text-xs font-semibold text-error-500 transition-colors hover:bg-red-50 disabled:cursor-not-allowed disabled:opacity-50"
                    [title]="'history.buttons.deleteTitle' | translate"
                  >
                    {{ 'history.buttons.delete' | translate }}
                  </button>
                </div>
              </article>
            }
          </div>

          @if (state.pagination.totalPages > 1) {
            <div class="mt-2 flex flex-wrap items-center justify-center gap-3 rounded-xl border border-slate-200 bg-white px-4 py-3 shadow-sm">
              <button
                (click)="goToPage(state.pagination.page - 1, state.pagination.totalPages)"
                [disabled]="state.pagination.page === 1"
                class="rounded-lg border border-slate-300 px-3 py-1.5 text-sm font-medium text-slate-700 transition-colors hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-50"
              >
                {{ 'common.previous' | translate }}
              </button>
              <span class="text-sm font-medium text-slate-600">
                {{ 'history.pagination.page' | translate: {page: state.pagination.page, totalPages: state.pagination.totalPages} }}
              </span>
              <button
                (click)="goToPage(state.pagination.page + 1, state.pagination.totalPages)"
                [disabled]="state.pagination.page === state.pagination.totalPages"
                class="rounded-lg border border-slate-300 px-3 py-1.5 text-sm font-medium text-slate-700 transition-colors hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-50"
              >
                {{ 'common.next' | translate }}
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
  private translate = inject(TranslateService);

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
    this.pagination$.pipe(take(1)).subscribe(pagination => {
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
    if (!confirm(this.translate.instant('history.buttons.confirmDelete'))) {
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
        return 'bg-emerald-100 text-emerald-700';
      case 'pending':
        return 'bg-amber-100 text-amber-700';
      case 'failed':
        return 'bg-red-100 text-red-700';
      default:
        return 'bg-slate-100 text-slate-700';
    }
  }
}
