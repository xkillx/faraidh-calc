import { Component, inject, OnDestroy, OnInit } from '@angular/core';
import { CommonModule } from '@angular/common';
import { ReactiveFormsModule } from '@angular/forms';
import { Observable, combineLatest, map, Subscription, take } from 'rxjs';

import { CalculatorStateService, ToastNotificationService } from '../../../core';
import { CardComponent, ButtonComponent, LoadingComponent, AlertComponent } from '../../../shared/components';
import { EstateFormComponent, EstateData } from '../estate-form';
import { HeirSelectorComponent } from '../heir-selector';
import { ResultTableComponent } from '../result-table';
import { ExplanationPanelComponent } from '../explanation-panel';

type UiHeirInput = { type: string; count: number };

@Component({
  selector: 'app-calculator-page',
  standalone: true,
  imports: [
    CommonModule,
    ReactiveFormsModule,
    CardComponent,
    ButtonComponent,
    LoadingComponent,
    AlertComponent,
    EstateFormComponent,
    HeirSelectorComponent,
    ResultTableComponent,
    ExplanationPanelComponent,
  ],
  template: `
    <div class="space-y-6">
      <div>
        <h1 class="text-3xl font-semibold text-slate-800">Dashboard</h1>
        <p class="mt-1 text-sm text-slate-500">Perhitungan warisan Islam berbasis kaidah faraidh.</p>
      </div>

      <div class="grid gap-6 xl:grid-cols-12">
        <div class="xl:col-span-6">
          <app-card title="Masukkan Data" subtitle="Input harta, hutang, wasiat, dan komposisi ahli waris" customClass="p-5">
            <app-estate-form
              (valueChanges)="onEstateChange($event)"
              (formValid)="onFormValidityChange($event)"
            />

            <div class="mt-4 border-t border-slate-200 pt-4">
              <h3 class="mb-3 text-sm font-semibold text-slate-700">Ahli Waris</h3>
              <app-heir-selector (heirsChange)="onHeirsChange($event)" />
            </div>

            <div class="mt-5 flex gap-3">
              <app-button
                variant="primary"
                (click)="calculate()"
                [disabled]="!canCalculate()"
                [loading]="isCalculating"
                class="flex-1"
              >
                Hitung Pembagian
              </app-button>
              <app-button variant="secondary" (click)="reset()" class="flex-1">
                Reset
              </app-button>
            </div>
          </app-card>
        </div>

        <div class="xl:col-span-6">
          <app-card title="Aturan Faraidh" subtitle="Modul hukum yang dipakai dalam mesin perhitungan" customClass="p-5">
            <div class="grid grid-cols-2 gap-3 text-sm">
              <div class="rounded-lg border border-slate-200 bg-slate-50 p-3">
                <p class="font-semibold text-slate-800">Ashabul Furudh</p>
                <p class="text-slate-500">Pemilik bagian tetap</p>
              </div>
              <div class="rounded-lg border border-slate-200 bg-slate-50 p-3">
                <p class="font-semibold text-slate-800">Asabah</p>
                <p class="text-slate-500">Penerima sisa harta</p>
              </div>
              <div class="rounded-lg border border-slate-200 bg-slate-50 p-3">
                <p class="font-semibold text-slate-800">Hijab</p>
                <p class="text-slate-500">Penghalang waris</p>
              </div>
              <div class="rounded-lg border border-slate-200 bg-slate-50 p-3">
                <p class="font-semibold text-slate-800">Aul</p>
                <p class="text-slate-500">Penyesuaian jika total > 1</p>
              </div>
            </div>

            <div class="mt-4 rounded-lg border border-primary-100 bg-primary-50 p-3 text-sm text-primary-700">
              Penjelasan ayat dan kaidah fiqih ditampilkan pada hasil untuk menjaga transparansi hukum.
            </div>
          </app-card>
        </div>
      </div>

      <div id="calculation-results" class="space-y-6">
        @if (error$ | async; as error) {
          <app-alert type="error" [message]="error.message" [dismissible]="true" (close)="clearError()" />
        }

        @if (isLoading$ | async) {
          <app-card customClass="p-6">
            <app-loading message="Menghitung pembagian warisan..." />
          </app-card>
        }

        @if (calculationWithLoading$ | async; as data) {
          @if (data.calculation) {
            <app-card customClass="p-5">
              <app-result-table
                [distributions]="data.calculation.heirs"
                [gross]="data.calculation.estate.gross"
                [net]="data.calculation.estate.net"
                [debt]="data.calculation.estate.debt"
                [will]="data.calculation.estate.will"
                (print)="onPrint()"
                (exportJson)="onExport('json')"
                (exportCsv)="onExport('csv')"
              />
            </app-card>

            <app-card customClass="p-5">
              <app-explanation-panel
                [distributions]="data.calculation.heirs"
                [warnings]="data.calculation.warnings"
                [hasAul]="data.calculation.has_aul"
              />
            </app-card>
          } @else {
            <app-card customClass="p-6">
              <p class="text-sm text-slate-500">Belum ada hasil pembagian. Silakan isi data lalu jalankan kalkulasi.</p>
            </app-card>
          }
        }

        <div class="flex items-center justify-end gap-2">
          <app-button variant="secondary" (click)="onExport('json')" [disabled]="!(currentCalculation$ | async)">Bagikan JSON</app-button>
          <app-button variant="primary" (click)="onPrint()" [disabled]="!(currentCalculation$ | async)">Bagikan Hasil</app-button>
        </div>
      </div>
    </div>
  `,
})
export class CalculatorPageComponent implements OnInit, OnDestroy {
  private readonly stateService = inject(CalculatorStateService);
  private readonly toastService = inject(ToastNotificationService);

  estateData: EstateData = {
    estate_amount: 0,
    debt: 0,
    will_amount: 0,
  };

  selectedHeirs: UiHeirInput[] = [];
  isEstateFormValid = false;
  isCalculating = false;

  private subscriptions: Subscription[] = [];

  // Observable streams for reactive template
  readonly currentCalculation$ = this.stateService.currentCalculation$;
  readonly isLoading$ = this.stateService.isCalculating$;
  readonly error$ = this.stateService.error$;

  // Combined observable for calculation with loading state
  readonly calculationWithLoading$ = combineLatest([
    this.currentCalculation$,
    this.isLoading$
  ]).pipe(
    map(([calculation, isLoading]) => ({ calculation, isLoading }))
  );

  ngOnInit(): void {
    // Watch for calculation changes to scroll to results
    const scrollSub = this.currentCalculation$.subscribe(calculation => {
      if (calculation) {
        // Scroll to results after a short delay to ensure DOM is updated
        setTimeout(() => this.scrollToResults(), 100);
      }
    });
    this.subscriptions.push(scrollSub);
  }

  ngOnDestroy(): void {
    this.subscriptions.forEach(sub => sub.unsubscribe());
  }

  private scrollToResults(): void {
    const resultsElement = document.getElementById('calculation-results');
    if (resultsElement) {
      resultsElement.scrollIntoView({ behavior: 'smooth', block: 'start' });
    }
  }

  onEstateChange(data: EstateData): void {
    this.estateData = data;
  }

  onHeirsChange(heirs: UiHeirInput[]): void {
    this.selectedHeirs = heirs;
  }

  onFormValidityChange(isValid: boolean): void {
    this.isEstateFormValid = isValid;
  }

  canCalculate(): boolean {
    return (
      this.isEstateFormValid &&
      this.selectedHeirs.length > 0 &&
      !this.isCalculating
    );
  }

  calculate(): void {
    if (!this.canCalculate()) {
      return;
    }

    this.isCalculating = true;

    this.stateService.calculate(
      {
        estate_amount: this.estateData.estate_amount,
        debt: this.estateData.debt || 0,
        will_amount: this.estateData.will_amount || 0,
      },
      this.selectedHeirs as any
    ).subscribe({
      next: () => {
        this.isCalculating = false;
        this.toastService.success('Perhitungan berhasil dilakukan!');
      },
      error: (err: any) => {
        this.isCalculating = false;
        this.toastService.error(err.message || 'Perhitungan gagal. Silakan coba lagi.');
      },
    });
  }

  reset(): void {
    this.stateService.resetCalculation();
    this.estateData = {
      estate_amount: 0,
      debt: 0,
      will_amount: 0,
    };
    this.selectedHeirs = [];
  }

  clearError(): void {
    this.stateService.clearError();
  }

  onPrint(): void {
    window.print();
  }

  onExport(format: 'json' | 'csv'): void {
    this.currentCalculation$.subscribe(calculation => {
      if (!calculation) {
        return;
      }

      if (format === 'json') {
        this.stateService.exportCalculationAsJson(calculation.id).subscribe({
          next: (blob: Blob) => {
            this.downloadBlob(blob, `faraidh-calculation-${calculation.id}.json`, 'application/json');
          },
          error: (err: any) => {
            this.toastService.error(err.message || 'Gagal export kalkulasi.');
          },
        });
      } else if (format === 'csv') {
        this.stateService.exportCalculationAsCsv(calculation.id).subscribe({
          next: (blob: Blob) => {
            this.downloadBlob(blob, `faraidh-calculation-${calculation.id}.csv`, 'text/csv');
          },
          error: (err: any) => {
            this.toastService.error(err.message || 'Gagal export kalkulasi.');
          },
        });
      }
    });
  }

  private downloadBlob(blob: Blob, filename: string, mimeType: string): void {
    const url = window.URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = filename;
    a.type = mimeType;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    window.URL.revokeObjectURL(url);
  }

  parseAmount(amount: string): number {
    return parseFloat(amount) || 0;
  }
}
