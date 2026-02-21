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

      @if (warnings() && warnings().length > 0) {
        <div class="mb-4 p-3 bg-amber-50 border border-amber-200 rounded-lg">
          <p class="text-sm font-medium text-amber-800 mb-2">⚠️ Special Cases:</p>
          <ul class="text-sm text-amber-700 space-y-1">
            @for (warning of warnings(); track $index) {
              <li>• {{ warning }}</li>
            }
          </ul>
        </div>
      }

      @if (hasAul()) {
        <div class="mb-4 p-3 bg-blue-50 border border-blue-200 rounded-lg">
          <p class="text-sm text-blue-800">
            <strong>Aul (Proportional Reduction)</strong> was applied because the total fixed shares exceeded the available estate.
            All shares were reduced proportionally.
          </p>
        </div>
      }

      @if (explanations().length === 0) {
        <div class="text-center py-8 text-gray-500">
          Calculate inheritance to see fiqh explanations.
        </div>
      } @else {
        <div class="space-y-4">
          @for (item of explanations(); track item.heir) {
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
  warnings = input<string[]>([]);
  hasAul = input<boolean>(false);

  explanations(): ExplanationBlock[] {
    return this.distributions()
      .filter((d) => d.explanation || d.verse_reference)
      .map((d) => ({
        heir: this.formatHeirType(d.heir_type, d.count),
        verse: d.verse_reference || '',
        explanation: d.explanation || '',
      }));
  }

  private formatHeirType(type: string, count: number): string {
    // Convert PascalCase to space-separated words
    const formatted = type
      .replace(/([A-Z])/g, ' $1')
      .trim()
      .replace(/\b\w/g, l => l.toUpperCase());

    return count > 1 ? `${formatted} (${count})` : formatted;
  }
}
