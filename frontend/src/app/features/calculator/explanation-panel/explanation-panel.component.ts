import { Component, input } from '@angular/core';
import { CommonModule } from '@angular/common';
import { TranslateModule } from '@ngx-translate/core';
import type { HeirDistribution } from '../../../core/models';
import { DomSanitizer, SafeHtml } from '@angular/platform-browser';

interface ExplanationBlock {
  heir: string;
  verse: string;
  explanation: string;
}

@Component({
  selector: 'app-explanation-panel',
  standalone: true,
  imports: [CommonModule, TranslateModule],
  template: `
    <div class="space-y-4">
      <div>
        <h3 class="text-xl font-semibold text-slate-800">{{ 'explanationPanel.title' | translate }}</h3>
        <p class="mt-1 text-sm text-slate-500">{{ 'explanationPanel.subtitle' | translate }}</p>
      </div>

      @if (warnings() && warnings().length > 0) {
        <div class="rounded-xl border border-amber-200 bg-amber-50 p-4">
          <p class="mb-2 text-sm font-medium text-amber-800">{{ 'explanationPanel.specialConditions' | translate }}</p>
          <ul class="space-y-1 text-sm text-amber-700">
            @for (warning of warnings(); track $index) {
              <li>• {{ warning }}</li>
            }
          </ul>
        </div>
      }

      @if (hasAul()) {
        <div class="rounded-xl border border-blue-200 bg-blue-50 p-4">
          <p class="text-sm text-blue-800" [innerHTML]="'explanationPanel.aulApplied' | translate"></p>
        </div>
      }

      @if (explanations().length === 0) {
        <div class="rounded-xl border border-dashed border-slate-300 py-8 text-center text-slate-500">
          {{ 'explanationPanel.noExplanation' | translate }}
        </div>
      } @else {
        <div class="space-y-3">
          @for (item of explanations(); track item.heir) {
            <div class="rounded-xl border border-slate-200 bg-slate-50 p-4">
              <div class="mb-2 flex items-start justify-between gap-3">
                <h4 class="font-semibold text-slate-900">{{ item.heir }}</h4>
                @if (item.verse) {
                  <span class="rounded-md bg-primary-50 px-2 py-1 text-xs font-medium text-primary-700">
                    {{ item.verse }}
                  </span>
                }
              </div>
              <p class="text-sm text-slate-700">{{ item.explanation }}</p>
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
