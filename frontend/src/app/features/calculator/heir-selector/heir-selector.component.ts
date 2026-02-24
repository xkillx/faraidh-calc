import { Component, output, inject } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TranslateModule, TranslateService } from '@ngx-translate/core';
import type { UiHeirType } from '../../../core/models';

interface HeirOption {
  type: UiHeirType;
  labelKey: string;
  descriptionKey: string;
}

interface HeirConfig {
  count: number;
  names: string[];
}

@Component({
  selector: 'app-heir-selector',
  standalone: true,
  imports: [FormsModule, TranslateModule],
  template: `
    <div class="space-y-3">
      <div class="flex items-center justify-between">
        <p class="text-xs font-medium uppercase tracking-wide text-slate-500">{{ 'heirSelector.title' | translate }}</p>
        <span class="rounded-full bg-primary-50 px-2.5 py-1 text-xs font-semibold text-primary-700">
          {{ 'heirSelector.selectedCount' | translate: {count: selectedHeirTypesCount()} }}
        </span>
      </div>

      <div class="space-y-2 rounded-xl border border-slate-200 bg-slate-50/60 p-3">
        @for (heir of heirOptions; track heir.type) {
          <div class="rounded-lg border border-slate-200 bg-white">
            <div class="flex items-center justify-between px-3 py-2.5">
              <div>
                <p class="text-sm font-medium text-slate-700">{{ heir.labelKey | translate }}</p>
                <p class="text-xs text-slate-400">{{ heir.descriptionKey | translate }}</p>
              </div>

              <input
                type="number"
                [(ngModel)]="heirs[heir.type].count"
                (ngModelChange)="onCountChange(heir.type, $event)"
                min="0"
                max="50"
                class="w-20 rounded-lg border border-slate-300 bg-slate-50 px-2 py-1.5 text-center text-sm font-medium text-slate-700 focus:border-primary-700 focus:bg-white focus:outline-none"
              />
            </div>

            @if (heirs[heir.type].count > 0) {
              <div class="border-t border-slate-100 bg-slate-50 px-3 py-2">
                <p class="mb-2 text-xs font-medium text-slate-600">{{ 'heirSelector.heirNames' | translate: {type: heir.labelKey | translate} }}</p>
                <div class="grid grid-cols-2 gap-2 sm:grid-cols-3">
                  @for (i of getCountArray(heirs[heir.type].count); track i) {
                    <input
                      type="text"
                      [(ngModel)]="heirs[heir.type].names[i]"
                      (ngModelChange)="onNameChange()"
                      [placeholder]="'{{ heir.labelKey | translate }} ' + (i + 1)"
                      class="rounded-md border border-slate-300 bg-white px-2 py-1.5 text-xs text-slate-700 placeholder:text-slate-400 focus:border-primary-700 focus:outline-none"
                    />
                  }
                </div>
              </div>
            }
          </div>
        }
      </div>

      @if (validationError()) {
        <div class="rounded-lg border border-error-500/20 bg-red-50 p-2 text-xs text-error-500">
          ✕ {{ validationError() }}
        </div>
      }

      <div class="flex flex-wrap items-center justify-between gap-2 pt-1">
        <p class="text-xs text-slate-500">{{ 'heirSelector.hint' | translate }}</p>
        <button
          (click)="clearAll()"
          class="rounded-md px-2 py-1 text-xs font-medium text-slate-600 transition-colors hover:bg-slate-100 hover:text-slate-800"
        >
          {{ 'heirSelector.resetButton' | translate }}
        </button>
      </div>
    </div>
  `,
})
export class HeirSelectorComponent {
  protected readonly translate = inject(TranslateService);
  readonly heirsChange = output<Array<{ type: UiHeirType; count: number; names: string[] }>>();

  heirOptions: HeirOption[] = [
    { type: 'husband', labelKey: 'heirSelector.types.husband.label', descriptionKey: 'heirSelector.types.husband.description' },
    { type: 'wife', labelKey: 'heirSelector.types.wife.label', descriptionKey: 'heirSelector.types.wife.description' },
    { type: 'son', labelKey: 'heirSelector.types.son.label', descriptionKey: 'heirSelector.types.son.description' },
    { type: 'daughter', labelKey: 'heirSelector.types.daughter.label', descriptionKey: 'heirSelector.types.daughter.description' },
    { type: 'father', labelKey: 'heirSelector.types.father.label', descriptionKey: 'heirSelector.types.father.description' },
    { type: 'mother', labelKey: 'heirSelector.types.mother.label', descriptionKey: 'heirSelector.types.mother.description' },
    { type: 'paternal_grandfather', labelKey: 'heirSelector.types.paternal_grandfather.label', descriptionKey: 'heirSelector.types.paternal_grandfather.description' },
    { type: 'full_sister', labelKey: 'heirSelector.types.full_sister.label', descriptionKey: 'heirSelector.types.full_sister.description' },
    { type: 'paternal_half_sister', labelKey: 'heirSelector.types.paternal_half_sister.label', descriptionKey: 'heirSelector.types.paternal_half_sister.description' },
    { type: 'maternal_half_sibling', labelKey: 'heirSelector.types.maternal_half_sibling.label', descriptionKey: 'heirSelector.types.maternal_half_sibling.description' },
  ];

  heirs: Record<UiHeirType, HeirConfig> = {
    husband: { count: 0, names: [] },
    wife: { count: 0, names: [] },
    son: { count: 0, names: [] },
    daughter: { count: 0, names: [] },
    father: { count: 0, names: [] },
    mother: { count: 0, names: [] },
    paternal_grandfather: { count: 0, names: [] },
    full_sister: { count: 0, names: [] },
    paternal_half_sister: { count: 0, names: [] },
    maternal_half_sibling: { count: 0, names: [] },
  };

  validationError(): string {
    const enabledHeirs = Object.entries(this.heirs).filter(([_, h]) => h.count > 0);

    if (enabledHeirs.length === 0) {
      return this.translate.instant('heirSelector.validationError');
    }

    for (const [_, heir] of enabledHeirs) {
      if (heir.count < 1) {
        return this.translate.instant('heirSelector.invalidCount');
      }

      // Validate names are provided when count > 1
      if (heir.count > 1) {
        const missingNames = heir.names.some((name, idx) => idx < heir.count && !name?.trim());
        if (missingNames) {
          return this.translate.instant('heirSelector.namesRequired');
        }
      }
    }

    return '';
  }

  onCountChange(type: UiHeirType, count: number): void {
    const normalizedCount = Math.max(0, Math.min(50, Number(count) || 0));
    const existingNames = this.heirs[type].names;

    this.heirs[type].count = normalizedCount;
    this.heirs[type].names = Array.from({ length: normalizedCount }, (_, idx) => existingNames[idx] || '');

    this.emitHeirs();
  }

  onNameChange(): void {
    this.emitHeirs();
  }

  emitHeirs(): void {
    const selectedHeirs = Object.entries(this.heirs)
      .filter(([_, h]) => h.count > 0)
      .map(([type, h]) => ({
        type: type as UiHeirType,
        count: h.count,
        names: h.names.slice(0, h.count) // Only include names up to count
      }));

    this.heirsChange.emit(selectedHeirs);
  }

  clearAll(): void {
    for (const key of Object.keys(this.heirs)) {
      this.heirs[key as UiHeirType] = { count: 0, names: [] };
    }
    this.emitHeirs();
  }

  selectedHeirTypesCount(): number {
    return Object.values(this.heirs).filter((heir) => heir.count > 0).length;
  }

  getSelectedHeirs(): Array<{ type: UiHeirType; count: number; names: string[] }> {
    return Object.entries(this.heirs)
      .filter(([_, h]) => h.count > 0)
      .map(([type, h]) => ({
        type: type as UiHeirType,
        count: h.count,
        names: h.names.slice(0, h.count)
      }));
  }

  isValid(): boolean {
    return this.validationError() === '';
  }

  // Helper to create an array of indices for *ngFor
  getCountArray(count: number): number[] {
    return Array.from({ length: count }, (_, i) => i);
  }
}
