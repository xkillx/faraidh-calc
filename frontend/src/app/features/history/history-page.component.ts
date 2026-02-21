import { Component } from '@angular/core';
import { CardComponent } from '../../shared/components';

@Component({
  selector: 'app-history-page',
  standalone: true,
  imports: [CardComponent],
  template: `
    <div class="max-w-7xl mx-auto">
      <div class="mb-6">
        <h1 class="text-2xl font-semibold text-gray-900">Calculation History</h1>
        <p class="text-sm text-gray-500 mt-1">View your previous inheritance calculations</p>
      </div>

      <app-card>
        <div class="text-center py-12">
          <p class="text-gray-500">History feature coming soon on Day 6</p>
        </div>
      </app-card>
    </div>
  `,
})
export class HistoryPageComponent {}
