import { Component, input, output } from '@angular/core';
import { CommonModule } from '@angular/common';
import type { HeirDistribution } from '../../../core/models';
import { TableComponent, type TableColumn } from '../../../shared/components';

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
          >
            🖨️ Print
          </button>
          <button
            (click)="export.emit()"
            class="px-3 py-1.5 text-sm border border-gray-300 rounded-lg hover:bg-gray-50 transition-colors"
          >
            📥 Export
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
          <div class="grid grid-cols-2 gap-4 text-sm">
            <div>
              <span class="text-gray-500">Total Estate:</span>
              <span class="ml-2 font-medium">{{ formatCurrency(totalEstate()) }}</span>
            </div>
            <div>
              <span class="text-gray-500">Net Estate:</span>
              <span class="ml-2 font-medium">{{ formatCurrency(netEstate()) }}</span>
            </div>
            <div>
              <span class="text-gray-500">Debt Deducted:</span>
              <span class="ml-2 font-medium">{{ formatCurrency(debt()) }}</span>
            </div>
            <div>
              <span class="text-gray-500">Will Deducted:</span>
              <span class="ml-2 font-medium">{{ formatCurrency(will()) }}</span>
            </div>
          </div>
        </div>
      }
    </div>
  `,
})
export class ResultTableComponent {
  distributions = input.required<HeirDistribution[]>();
  totalEstate = input.required<number>();
  netEstate = input.required<number>();
  debt = input.required<number>();
  will = input.required<number>();

  print = output<void>();
  export = output<void>();

  tableColumns: TableColumn[] = [
    { key: 'heir_type', header: 'Heir' },
    { key: 'count', header: 'Count' },
    { key: 'fraction', header: 'Fraction', mono: true },
    { key: 'percentage', header: 'Percentage' },
    { key: 'amount', header: 'Amount' },
  ];

  tableData(): Record<string, any>[] {
    return this.distributions().map((d) => ({
      heir_type: this.formatHeirType(d.heir_type),
      count: d.count,
      fraction: `${d.fraction_numerator}/${d.fraction_denominator}`,
      percentage: `${(d.percentage * 100).toFixed(2)}%`,
      amount: this.formatCurrency(d.amount),
    }));
  }

  private formatHeirType(type: string): string {
    return type
      .split('_')
      .map((word) => word.charAt(0).toUpperCase() + word.slice(1))
      .join(' ');
  }

  formatCurrency(amount: number): string {
    return new Intl.NumberFormat('id-ID', {
      style: 'currency',
      currency: 'IDR',
      minimumFractionDigits: 0,
      maximumFractionDigits: 0,
    }).format(amount);
  }
}
