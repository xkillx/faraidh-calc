import { Component, input, output } from '@angular/core';
import { CommonModule } from '@angular/common';
import type { HeirDistribution, FractionDto } from '../../../core/models';
import { TableComponent, type TableColumn } from '../../../shared/components';

/**
 * Format currency for display
 */
function formatCurrency(amountStr: string): string {
  const amount = parseFloat(amountStr) || 0;
  return new Intl.NumberFormat('id-ID', {
    style: 'currency',
    currency: 'IDR',
    minimumFractionDigits: 0,
    maximumFractionDigits: 0,
  }).format(amount);
}

/**
 * Format heir type for display (convert PascalCase to Title Case)
 */
function formatHeirType(type: string): string {
  // Convert PascalCase to space-separated words
  return type
    .replace(/([A-Z])/g, ' $1')
    .trim()
    .replace(/\b\w/g, l => l.toUpperCase());
}

/**
 * Format fraction for display
 */
function formatFraction(fraction: FractionDto): string {
  return fraction.display || `${fraction.numerator}/${fraction.denominator}`;
}

@Component({
  selector: 'app-result-table',
  standalone: true,
  imports: [CommonModule, TableComponent],
  template: `
    <div class="space-y-4">
      <div class="flex items-center justify-between">
        <h3 class="text-base font-semibold text-gray-900">Calculation Results</h3>
        <div class="flex gap-2">
          <button
            (click)="print.emit()"
            class="px-3 py-1.5 text-sm border border-gray-300 rounded-lg hover:bg-gray-50 transition-colors"
            title="Print results"
          >
            🖨️ Print
          </button>
          <button
            (click)="exportJson.emit()"
            class="px-3 py-1.5 text-sm border border-gray-300 rounded-lg hover:bg-gray-50 transition-colors"
            title="Export as JSON"
          >
            📄 JSON
          </button>
          <button
            (click)="exportCsv.emit()"
            class="px-3 py-1.5 text-sm border border-gray-300 rounded-lg hover:bg-gray-50 transition-colors"
            title="Export as CSV"
          >
            📊 CSV
          </button>
        </div>
      </div>

      @if (distributions().length === 0) {
        <div class="text-center py-8 text-gray-500">
          No results yet. Complete the form and click Calculate.
        </div>
      } @else {
        <app-table
          [columns]="tableColumns"
          [data]="tableData()"
          emptyMessage="No distributions available"
        />

        <div class="border-t border-gray-200 pt-4 mt-4">
          <h4 class="text-sm font-medium text-gray-900 mb-3">Estate Summary</h4>
          <div class="grid grid-cols-2 gap-4 text-sm">
            <div class="p-3 bg-gray-50 rounded-lg">
              <span class="text-gray-500 block text-xs">Total Estate</span>
              <span class="font-medium">{{ formatCurrency(gross()) }}</span>
            </div>
            <div class="p-3 bg-gray-50 rounded-lg">
              <span class="text-gray-500 block text-xs">Net Estate</span>
              <span class="font-medium">{{ formatCurrency(net()) }}</span>
            </div>
            <div class="p-3 bg-red-50 rounded-lg">
              <span class="text-red-600 block text-xs">Debt Deducted</span>
              <span class="font-medium text-red-700">{{ formatCurrency(debt()) }}</span>
            </div>
            <div class="p-3 bg-amber-50 rounded-lg">
              <span class="text-amber-600 block text-xs">Will Deducted</span>
              <span class="font-medium text-amber-700">{{ formatCurrency(will()) }}</span>
            </div>
          </div>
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

  tableColumns: TableColumn[] = [
    { key: 'heir_type', header: 'Heir' },
    { key: 'count', header: 'Count' },
    { key: 'fraction', header: 'Fraction', mono: true },
    { key: 'percentage', header: 'Percentage' },
    { key: 'amount', header: 'Amount' },
  ];

  tableData(): Record<string, any>[] {
    return this.distributions().map((d) => ({
      heir_type: formatHeirType(d.heir_type),
      count: d.count,
      fraction: formatFraction(d.fraction),
      percentage: d.percentage,
      amount: formatCurrency(d.amount),
    }));
  }

  formatCurrency(amountStr: string): string {
    return formatCurrency(amountStr);
  }
}
