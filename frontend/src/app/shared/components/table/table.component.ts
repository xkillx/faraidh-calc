import { Component, input } from '@angular/core';
import { CommonModule } from '@angular/common';

export interface TableColumn {
  key: string;
  header: string;
  mono?: boolean;
}

@Component({
  selector: 'app-table',
  standalone: true,
  imports: [CommonModule],
  template: `
    <div class="overflow-x-auto">
      <table class="w-full text-sm border-collapse">
        <thead>
          <tr class="border-b border-gray-200">
            @for (col of columns(); track col.key) {
              <th class="text-left py-3 px-4 text-gray-500 font-medium">{{ col.header }}</th>
            }
          </tr>
        </thead>
        <tbody>
          @if (data().length === 0) {
            <tr>
              <td [attr.colspan]="columns().length" class="text-center py-8 text-gray-500">
                {{ emptyMessage() }}
              </td>
            </tr>
          } @else {
            @for (row of data(); track $index) {
              <tr class="border-b border-gray-100 hover:bg-gray-50 transition-colors">
                @for (col of columns(); track col.key) {
                  <td
                    class="py-3 px-4"
                    [class.font-mono]="col.mono"
                  >
                    {{ row[col.key] }}
                  </td>
                }
              </tr>
            }
          }
        </tbody>
      </table>
    </div>
  `,
})
export class TableComponent {
  columns = input.required<TableColumn[]>();
  data = input.required<Record<string, any>[]>();
  emptyMessage = input('No data available');
}
