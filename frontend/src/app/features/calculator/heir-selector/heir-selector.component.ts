import { Component, output } from '@angular/core';
import { FormsModule } from '@angular/forms';
import type { UiHeirType } from '../../../core/models';

interface HeirOption {
  type: UiHeirType;
  label: string;
  description: string;
}

@Component({
  selector: 'app-heir-selector',
  standalone: true,
  imports: [FormsModule],
  template: `
    <div class="space-y-4">
      <h3 class="text-base font-semibold text-gray-900 mb-4">Select Heirs</h3>

      <div class="grid grid-cols-2 gap-3">
        @for (heir of heirOptions; track heir.type) {
          <div
            [class.border-primary-800]="heirs[heir.type]?.enabled"
            [class.bg-primary-50]="heirs[heir.type]?.enabled"
            class="border border-gray-200 rounded-lg p-4 bg-white transition-all"
          >
            <div class="flex items-center justify-between mb-2">
              <span class="font-medium text-sm">{{ heir.label }}</span>
              <label class="relative inline-flex items-center cursor-pointer">
                <input
                  type="checkbox"
                  [(ngModel)]="heirs[heir.type].enabled"
                  (ngModelChange)="onHeirToggle(heir.type, $event)"
                  class="sr-only peer"
                />
                <div
                  class="w-9 h-5 bg-gray-200 peer-focus:outline-none peer-focus:ring-2 peer-focus:ring-primary-800 rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-gray-300 after:border after:rounded-full after:h-4 after:w-4 after:transition-all peer-checked:bg-primary-800"
                ></div>
              </label>
            </div>
            <p class="text-xs text-gray-500 mb-2">{{ heir.description }}</p>

            @if (heirs[heir.type]?.enabled) {
              <div class="flex items-center gap-2">
                <label class="text-xs text-gray-600">Count:</label>
                <input
                  type="number"
                  [(ngModel)]="heirs[heir.type].count"
                  (ngModelChange)="onCountChange(heir.type, $event)"
                  min="1"
                  max="50"
                  class="w-20 px-2 py-1 text-sm border border-gray-300 rounded focus:outline-none focus:ring-1 focus:ring-primary-800"
                />
              </div>
            }
          </div>
        }
      </div>

      @if (validationError()) {
        <div class="text-xs text-error-500 bg-red-50 p-2 rounded">
          ✕ {{ validationError() }}
        </div>
      }

      <div class="flex justify-end pt-2">
        <button
          (click)="clearAll()"
          class="text-sm text-gray-600 hover:text-gray-800 transition-colors"
        >
          Clear All
        </button>
      </div>
    </div>
  `,
})
export class HeirSelectorComponent {
  readonly heirsChange = output<Array<{ type: UiHeirType; count: number }>>();

  heirOptions: HeirOption[] = [
    { type: 'husband', label: 'Husband', description: 'Spouse - male' },
    { type: 'wife', label: 'Wife', description: 'Spouse - female' },
    { type: 'son', label: 'Son', description: 'Male child' },
    { type: 'daughter', label: 'Daughter', description: 'Female child' },
    { type: 'father', label: 'Father', description: 'Paternal grandfather' },
    { type: 'mother', label: 'Mother', description: 'Paternal grandmother' },
    { type: 'paternal_grandfather', label: 'Paternal Grandfather', description: "Father's father" },
    { type: 'full_sister', label: 'Full Sister', description: 'Same parents' },
    { type: 'paternal_half_sister', label: 'Paternal Half-Sister', description: 'Same father' },
    { type: 'maternal_half_sibling', label: 'Maternal Half-Sibling', description: 'Same mother' },
  ];

  heirs: Record<UiHeirType, { enabled: boolean; count: number }> = {
    husband: { enabled: false, count: 1 },
    wife: { enabled: false, count: 1 },
    son: { enabled: false, count: 1 },
    daughter: { enabled: false, count: 1 },
    father: { enabled: false, count: 1 },
    mother: { enabled: false, count: 1 },
    paternal_grandfather: { enabled: false, count: 1 },
    full_sister: { enabled: false, count: 1 },
    paternal_half_sister: { enabled: false, count: 1 },
    maternal_half_sibling: { enabled: false, count: 1 },
  };

  validationError(): string {
    const enabledHeirs = Object.entries(this.heirs).filter(([_, h]) => h.enabled);

    if (enabledHeirs.length === 0) {
      return 'At least one heir must be selected';
    }

    for (const [_, heir] of enabledHeirs) {
      if (heir.count < 1) {
        return 'All heir counts must be at least 1';
      }
    }

    return '';
  }

  onHeirToggle(type: UiHeirType, enabled: boolean): void {
    if (enabled && this.heirs[type].count < 1) {
      this.heirs[type].count = 1;
    }
    this.emitHeirs();
  }

  onCountChange(type: UiHeirType, count: number): void {
    if (count < 1) {
      this.heirs[type].count = 1;
    }
    this.emitHeirs();
  }

  emitHeirs(): void {
    const selectedHeirs = Object.entries(this.heirs)
      .filter(([_, h]) => h.enabled)
      .map(([type, h]) => ({ type: type as UiHeirType, count: h.count }));

    this.heirsChange.emit(selectedHeirs);
  }

  clearAll(): void {
    for (const key of Object.keys(this.heirs)) {
      this.heirs[key as UiHeirType] = { enabled: false, count: 1 };
    }
    this.emitHeirs();
  }

  getSelectedHeirs(): Array<{ type: UiHeirType; count: number }> {
    return Object.entries(this.heirs)
      .filter(([_, h]) => h.enabled)
      .map(([type, h]) => ({ type: type as UiHeirType, count: h.count }));
  }

  isValid(): boolean {
    return this.validationError() === '';
  }
}
