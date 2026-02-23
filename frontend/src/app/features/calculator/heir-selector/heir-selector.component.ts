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
    <div class="space-y-3">
      <div class="flex items-center justify-between">
        <p class="text-xs font-medium uppercase tracking-wide text-slate-500">Daftar Ahli Waris</p>
        <span class="rounded-full bg-primary-50 px-2.5 py-1 text-xs font-semibold text-primary-700">
          {{ selectedHeirTypesCount() }} jenis dipilih
        </span>
      </div>

      <div class="space-y-2 rounded-xl border border-slate-200 bg-slate-50/60 p-3">
        @for (heir of heirOptions; track heir.type) {
          <div
            class="flex items-center justify-between rounded-lg border border-slate-200 bg-white px-3 py-2.5"
          >
            <div>
              <p class="text-sm font-medium text-slate-700">{{ heir.label }}</p>
              <p class="text-xs text-slate-400">{{ heir.description }}</p>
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
        }
      </div>

      @if (validationError()) {
        <div class="rounded-lg border border-error-500/20 bg-red-50 p-2 text-xs text-error-500">
          ✕ {{ validationError() }}
        </div>
      }

      <div class="flex flex-wrap items-center justify-between gap-2 pt-1">
        <p class="text-xs text-slate-500">Masukkan 0 jika tidak ada ahli waris pada kategori tersebut.</p>
        <button
          (click)="clearAll()"
          class="rounded-md px-2 py-1 text-xs font-medium text-slate-600 transition-colors hover:bg-slate-100 hover:text-slate-800"
        >
          Reset Ahli Waris
        </button>
      </div>
    </div>
  `,
})
export class HeirSelectorComponent {
  readonly heirsChange = output<Array<{ type: UiHeirType; count: number }>>();

  heirOptions: HeirOption[] = [
    { type: 'husband', label: 'Suami', description: 'Pasangan laki-laki' },
    { type: 'wife', label: 'Istri', description: 'Pasangan perempuan' },
    { type: 'son', label: 'Anak Laki', description: 'Keturunan laki-laki' },
    { type: 'daughter', label: 'Anak Perempuan', description: 'Keturunan perempuan' },
    { type: 'father', label: 'Ayah', description: 'Ayah kandung pewaris' },
    { type: 'mother', label: 'Ibu', description: 'Ibu kandung pewaris' },
    { type: 'paternal_grandfather', label: 'Kakek', description: 'Ayah dari ayah' },
    { type: 'full_sister', label: 'Saudari Kandung', description: 'Satu ayah dan ibu' },
    { type: 'paternal_half_sister', label: 'Saudari Sebapak', description: 'Satu ayah' },
    { type: 'maternal_half_sibling', label: 'Saudara Seibu', description: 'Satu ibu' },
  ];

  heirs: Record<UiHeirType, { count: number }> = {
    husband: { count: 0 },
    wife: { count: 0 },
    son: { count: 0 },
    daughter: { count: 0 },
    father: { count: 0 },
    mother: { count: 0 },
    paternal_grandfather: { count: 0 },
    full_sister: { count: 0 },
    paternal_half_sister: { count: 0 },
    maternal_half_sibling: { count: 0 },
  };

  validationError(): string {
    const enabledHeirs = Object.entries(this.heirs).filter(([_, h]) => h.count > 0);

    if (enabledHeirs.length === 0) {
      return 'Minimal satu ahli waris harus diisi';
    }

    for (const [_, heir] of enabledHeirs) {
      if (heir.count < 1) {
        return 'Jumlah ahli waris tidak valid';
      }
    }

    return '';
  }

  onCountChange(type: UiHeirType, count: number): void {
    this.heirs[type].count = Math.max(0, Math.min(50, Number(count) || 0));
    this.emitHeirs();
  }

  emitHeirs(): void {
    const selectedHeirs = Object.entries(this.heirs)
      .filter(([_, h]) => h.count > 0)
      .map(([type, h]) => ({ type: type as UiHeirType, count: h.count }));

    this.heirsChange.emit(selectedHeirs);
  }

  clearAll(): void {
    for (const key of Object.keys(this.heirs)) {
      this.heirs[key as UiHeirType] = { count: 0 };
    }
    this.emitHeirs();
  }

  selectedHeirTypesCount(): number {
    return Object.values(this.heirs).filter((heir) => heir.count > 0).length;
  }

  getSelectedHeirs(): Array<{ type: UiHeirType; count: number }> {
    return Object.entries(this.heirs)
      .filter(([_, h]) => h.count > 0)
      .map(([type, h]) => ({ type: type as UiHeirType, count: h.count }));
  }

  isValid(): boolean {
    return this.validationError() === '';
  }
}
