import { Component, input, output, inject } from '@angular/core';
import { CommonModule } from '@angular/common';
import { TranslateModule, TranslateService } from '@ngx-translate/core';
import type { HeirDistribution, FractionDto } from '../../../core/models';

function formatCurrency(amountStr: string): string {
  const amount = parseFloat(amountStr) || 0;
  return new Intl.NumberFormat('id-ID', {
    style: 'currency',
    currency: 'IDR',
    minimumFractionDigits: 0,
    maximumFractionDigits: 0,
  }).format(amount);
}

function formatHeirType(type: string): string {
  return type
    .replace(/([A-Z])/g, ' $1')
    .trim()
    .replace(/\b\w/g, (letter) => letter.toUpperCase());
}

function formatFraction(fraction: FractionDto): string {
  return fraction.display || `${fraction.numerator}/${fraction.denominator}`;
}

@Component({
  selector: 'app-result-table',
  standalone: true,
  imports: [CommonModule, TranslateModule],
  template: `
    <div class="space-y-5">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h3 class="text-2xl font-semibold text-slate-800">{{ 'resultTable.title' | translate }}</h3>
          <p class="mt-1 text-sm text-slate-500">{{ 'resultTable.subtitle' | translate }}</p>
        </div>
        <div class="flex gap-2 text-sm">
          <button
            (click)="print.emit()"
            class="rounded-lg border border-slate-300 bg-white px-3 py-2 font-medium text-slate-700 transition-colors hover:bg-slate-50"
            [title]="'resultTable.exportButtons.pdfTitle' | translate"
          >
            {{ 'resultTable.exportButtons.pdf' | translate }}
          </button>
          <button
            (click)="exportJson.emit()"
            class="rounded-lg border border-slate-300 bg-white px-3 py-2 font-medium text-slate-700 transition-colors hover:bg-slate-50"
            [title]="'resultTable.exportButtons.jsonTitle' | translate"
          >
            {{ 'resultTable.exportButtons.json' | translate }}
          </button>
          <button
            (click)="exportCsv.emit()"
            class="rounded-lg border border-slate-300 bg-white px-3 py-2 font-medium text-slate-700 transition-colors hover:bg-slate-50"
            [title]="'resultTable.exportButtons.csvTitle' | translate"
          >
            {{ 'resultTable.exportButtons.csv' | translate }}
          </button>
        </div>
      </div>

      @if (distributions().length === 0) {
        <div class="rounded-xl border border-dashed border-slate-300 py-10 text-center text-slate-500">
          {{ 'resultTable.noResults' | translate }}
        </div>
      } @else {
        <div class="grid gap-5 xl:grid-cols-12">
          <div class="xl:col-span-8 overflow-x-auto rounded-xl border border-slate-200 bg-white">
            <table class="w-full min-w-[760px] border-collapse text-sm">
              <thead class="bg-slate-50 text-slate-600">
                <tr>
                  <th class="px-4 py-3 text-left font-semibold">{{ 'resultTable.table.name' | translate }}</th>
                  <th class="px-4 py-3 text-left font-semibold">{{ 'resultTable.table.type' | translate }}</th>
                  <th class="px-4 py-3 text-left font-semibold">{{ 'resultTable.table.fraction' | translate }}</th>
                  <th class="px-4 py-3 text-left font-semibold">{{ 'resultTable.table.percentage' | translate }}</th>
                  <th class="px-4 py-3 text-left font-semibold">{{ 'resultTable.table.amount' | translate }}</th>
                  <th class="px-4 py-3 text-left font-semibold">{{ 'resultTable.table.explanation' | translate }}</th>
                </tr>
              </thead>
              <tbody>
                @for (item of distributions(); track item.id) {
                  <tr class="border-t border-slate-100 hover:bg-slate-50/60">
                    <td class="px-4 py-3 font-medium text-slate-800">
                      {{ item.name || formatHeirType(item.heir_type) }}
                    </td>
                    <td class="px-4 py-3 text-slate-700">{{ formatHeirType(item.heir_type) }}</td>
                    <td class="px-4 py-3 font-mono text-slate-700">{{ formatFraction(item.fraction) }}</td>
                    <td class="px-4 py-3 text-slate-700">{{ displayPercentage(item) }}</td>
                    <td class="px-4 py-3 font-medium text-slate-800">{{ formatCurrency(item.amount) }}</td>
                    <td class="px-4 py-3 text-xs text-slate-600">{{ shortExplanation(item.explanation) }}</td>
                  </tr>
                }
              </tbody>
            </table>
          </div>

          <div class="xl:col-span-4 rounded-xl border border-slate-200 bg-white p-4">
            <p class="text-sm font-semibold text-slate-700">{{ 'resultTable.chart.title' | translate }}</p>
            <div class="mx-auto flex h-44 w-44 items-center justify-center rounded-full" [style.background]="chartGradient()">
              <div class="h-[140px] w-[140px] rounded-full bg-white"></div>
            </div>

            <div class="mt-4 space-y-2 text-sm">
              @for (item of chartItems(); track item.label) {
                <div class="flex items-center justify-between gap-2">
                  <div class="flex items-center gap-2">
                    <span class="h-2.5 w-2.5 rounded-full" [style.backgroundColor]="item.color"></span>
                    <span class="text-slate-700">{{ item.label }}</span>
                  </div>
                  <span class="text-slate-600">{{ item.amount }}</span>
                </div>
              }
            </div>
          </div>
        </div>

        <div class="grid gap-3 text-sm md:grid-cols-4">
          <div class="rounded-lg border border-slate-200 bg-slate-50 p-3">
            <p class="text-xs text-slate-500">{{ 'resultTable.summary.totalEstate' | translate }}</p>
            <p class="font-semibold text-slate-800">{{ formatCurrency(gross()) }}</p>
          </div>
          <div class="rounded-lg border border-red-200 bg-red-50 p-3">
            <p class="text-xs text-red-600">{{ 'resultTable.summary.debt' | translate }}</p>
            <p class="font-semibold text-red-700">{{ formatCurrency(debt()) }}</p>
          </div>
          <div class="rounded-lg border border-amber-200 bg-amber-50 p-3">
            <p class="text-xs text-amber-600">{{ 'resultTable.summary.will' | translate }}</p>
            <p class="font-semibold text-amber-700">{{ formatCurrency(will()) }}</p>
          </div>
          <div class="rounded-lg border border-emerald-200 bg-emerald-50 p-3">
            <p class="text-xs text-emerald-600">{{ 'resultTable.summary.netEstate' | translate }}</p>
            <p class="font-semibold text-emerald-700">{{ formatCurrency(net()) }}</p>
          </div>
        </div>

        <div class="rounded-xl border border-success-500/20 bg-emerald-50 px-4 py-3">
          <p class="text-sm font-medium text-emerald-700">{{ 'resultTable.shariahNote.title' | translate }}</p>
          <p class="text-xs text-emerald-600">{{ 'resultTable.shariahNote.description' | translate }}</p>
        </div>
      }
    </div>
  `,
})
export class ResultTableComponent {
  distributions = input.required<HeirDistribution[]>();
  gross = input.required<string>();
  net = input.required<string>();
  debt = input.required<string>();
  will = input.required<string>();

  print = output<void>();
  exportJson = output<void>();
  exportCsv = output<void>();

  private readonly colors = ['#0ea5a4', '#22c55e', '#eab308', '#38bdf8', '#6366f1', '#f97316'];

  chartItems(): Array<{ label: string; amount: string; color: string; percent: number }> {
    return this.distributions().map((item, index) => ({
      label: item.name || formatHeirType(item.heir_type),
      amount: formatCurrency(item.amount),
      color: this.colors[index % this.colors.length],
      percent: this.resolvePercent(item),
    }));
  }

  chartGradient(): string {
    const segments = this.chartItems();
    const totalPercent = segments.reduce((sum, segment) => sum + segment.percent, 0);

    if (totalPercent <= 0) {
      return 'conic-gradient(#e2e8f0 0% 100%)';
    }

    let start = 0;
    const stops = segments.map((segment) => {
      const normalizedPercent = (segment.percent / totalPercent) * 100;
      const end = start + normalizedPercent;
      const stop = `${segment.color} ${start}% ${end}%`;
      start = end;
      return stop;
    });

    return `conic-gradient(${stops.join(', ')})`;
  }

  private parsePercent(value: string): number {
    const parsed = parseFloat((value || '').replace('%', ''));
    return Number.isFinite(parsed) ? parsed : 0;
  }

  private parseAmount(value: string): number {
    const parsed = parseFloat(value || '0');
    return Number.isFinite(parsed) ? parsed : 0;
  }

  private netAmountNumber(): number {
    return this.parseAmount(this.net());
  }

  private resolvePercent(item: HeirDistribution): number {
    const parsedPercent = this.parsePercent(item.percentage);
    if (parsedPercent > 0) {
      return parsedPercent;
    }

    const net = this.netAmountNumber();
    if (net <= 0) {
      return 0;
    }

    return (this.parseAmount(item.amount) / net) * 100;
  }

  displayPercentage(item: HeirDistribution): string {
    return `${this.resolvePercent(item).toFixed(2)}%`;
  }

  shortExplanation(text: string): string {
    if (!text) {
      return '-';
    }

    return text.length > 92 ? `${text.slice(0, 92)}...` : text;
  }

  formatHeirType(type: string): string {
    return formatHeirType(type);
  }

  formatFraction(fraction: FractionDto): string {
    return formatFraction(fraction);
  }

  formatCurrency(amountStr: string): string {
    return formatCurrency(amountStr);
  }
}
