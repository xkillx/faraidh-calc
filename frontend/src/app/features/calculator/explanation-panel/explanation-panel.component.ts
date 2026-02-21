import { Component, input } from '@angular/core';
import { CommonModule } from '@angular/common';
import type { HeirDistribution } from '../../../core/models';

interface ExplanationBlock {
  heir: string;
  verse: string;
  explanation: string;
}

@Component({
  selector: 'app-explanation-panel',
  standalone: true,
  imports: [CommonModule],
  template: `
    <div class="space-y-4">
      <h3 class="text-base font-semibold text-gray-900 mb-4">Fiqh Explanation</h3>

      @if (explanations().length === 0) {
        <div class="text-center py-8 text-gray-500">
          Calculate inheritance to see fiqh explanations.
        </div>
      } @else {
        <div class="space-y-4">
          @for (item of explanations(); track $index) {
            <div class="border border-gray-200 rounded-lg p-4 bg-gray-50">
              <div class="flex items-start justify-between mb-2">
                <h4 class="font-semibold text-gray-900">{{ item.heir }}</h4>
                @if (item.verse) {
                  <span class="text-xs text-primary-600 bg-primary-50 px-2 py-1 rounded">
                    {{ item.verse }}
                  </span>
                }
              </div>
              <p class="text-sm text-gray-700">{{ item.explanation }}</p>
            </div>
          }
        </div>
      }
    </div>
  `,
})
export class ExplanationPanelComponent {
  distributions = input.required<HeirDistribution[]>();

  explanations(): ExplanationBlock[] {
    return this.distributions()
      .filter((d) => d.fiqh_explanation || d.quranic_reference)
      .map((d) => ({
        heir: this.formatHeirType(d.heir_type, d.count),
        verse: d.quranic_reference || '',
        explanation: d.fiqh_explanation || '',
      }));
  }

  private formatHeirType(type: string, count: number): string {
    const formatted = type
      .split('_')
      .map((word) => word.charAt(0).toUpperCase() + word.slice(1))
      .join(' ');

    return count > 1 ? `${formatted} (${count})` : formatted;
  }
}
