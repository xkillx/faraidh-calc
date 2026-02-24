import { Component, inject, OnDestroy, OnInit } from '@angular/core';
import { CommonModule } from '@angular/common';
import { ReactiveFormsModule } from '@angular/forms';
import { Observable, combineLatest, map, Subscription, take } from 'rxjs';
import { TranslateModule } from '@ngx-translate/core';

import { CalculatorStateService, ToastNotificationService } from '../../../core';
import { CardComponent, ButtonComponent, LoadingComponent, AlertComponent } from '../../../shared/components';
import { EstateFormComponent, EstateData } from '../estate-form';
import { HeirSelectorComponent } from '../heir-selector';
import { ResultTableComponent } from '../result-table';
import { ExplanationPanelComponent } from '../explanation-panel';

type UiHeirInput = { type: string; count: number; names?: string[] };

@Component({
  selector: 'app-calculator-page',
  standalone: true,
  imports: [
    CommonModule,
    ReactiveFormsModule,
    TranslateModule,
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
      <div class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm sm:p-6">
        <div class="flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
          <div>
            <p class="text-xs font-semibold uppercase tracking-[0.18em] text-slate-400">{{ 'nav.dashboard' | translate }}</p>
            <h1 class="mt-1 text-3xl font-semibold text-slate-800">{{ 'calculator.title' | translate }}</h1>
            <p class="mt-1 text-sm text-slate-500">{{ 'calculator.subtitle' | translate }}</p>
          </div>
          <div class="grid grid-cols-3 gap-2 text-center text-xs sm:min-w-[340px]">
            <div class="rounded-xl border border-slate-200 bg-slate-50 px-3 py-2.5">
              <p class="font-semibold text-slate-700">{{ 'calculator.step1.title' | translate }}</p>
              <p class="mt-0.5 text-slate-500">{{ 'calculator.step1.label' | translate }}</p>
            </div>
            <div class="rounded-xl border border-slate-200 bg-slate-50 px-3 py-2.5">
              <p class="font-semibold text-slate-700">{{ 'calculator.step2.title' | translate }}</p>
              <p class="mt-0.5 text-slate-500">{{ 'calculator.step2.label' | translate }}</p>
            </div>
            <div class="rounded-xl border border-slate-200 bg-slate-50 px-3 py-2.5">
              <p class="font-semibold text-slate-700">{{ 'calculator.step3.title' | translate }}</p>
              <p class="mt-0.5 text-slate-500">{{ 'calculator.step3.label' | translate }}</p>
            </div>
          </div>
        </div>
      </div>

      <div class="grid gap-6 xl:grid-cols-12">
        <div class="xl:col-span-7">
          <app-card [title]="'calculator.card.title' | translate" [subtitle]="'calculator.card.subtitle' | translate" customClass="p-6">
            <app-estate-form
              (valueChanges)="onEstateChange($event)"
              (formValid)="onFormValidityChange($event)"
            />

            <div class="mt-5 border-t border-slate-200 pt-5">
              <h3 class="mb-3 text-sm font-semibold text-slate-700">{{ 'calculator.heirsSection' | translate }}</h3>
              <app-heir-selector (heirsChange)="onHeirsChange($event)" />
            </div>

            <div class="mt-6 flex flex-wrap gap-3">
              <app-button
                variant="primary"
                (click)="calculate()"
                [disabled]="!canCalculate()"
                [loading]="isCalculating"
                class="min-w-[180px] flex-1"
              >
                {{ 'calculator.calculateButton' | translate }}
              </app-button>
              <app-button variant="secondary" (click)="reset()" class="min-w-[140px] flex-1">
                {{ 'common.reset' | translate }}
              </app-button>
            </div>
          </app-card>
        </div>

        <div class="space-y-6 xl:col-span-5">
          <app-card [title]="'calculator.guideCard.title' | translate" [subtitle]="'calculator.guideCard.subtitle' | translate" customClass="p-6">
            <ol class="space-y-3 text-sm text-slate-600">
              <li class="flex items-start gap-3">
                <span class="mt-0.5 inline-flex size-6 shrink-0 items-center justify-center rounded-full bg-primary-100 text-xs font-semibold text-primary-800">1</span>
                <p>{{ 'calculator.guideCard.step1' | translate }}</p>
              </li>
              <li class="flex items-start gap-3">
                <span class="mt-0.5 inline-flex size-6 shrink-0 items-center justify-center rounded-full bg-primary-100 text-xs font-semibold text-primary-800">2</span>
                <p>{{ 'calculator.guideCard.step2' | translate }}</p>
              </li>
              <li class="flex items-start gap-3">
                <span class="mt-0.5 inline-flex size-6 shrink-0 items-center justify-center rounded-full bg-primary-100 text-xs font-semibold text-primary-800">3</span>
                <p>{{ 'calculator.guideCard.step3' | translate }}</p>
              </li>
            </ol>
          </app-card>

          <app-card [title]="'calculator.rulesCard.title' | translate" [subtitle]="'calculator.rulesCard.subtitle' | translate" customClass="p-6">
            <div class="grid grid-cols-2 gap-3 text-sm">
              <div class="rounded-lg border border-slate-200 bg-slate-50 p-3">
                <p class="font-semibold text-slate-800">{{ 'calculator.rulesCard.ashabulFurudh.title' | translate }}</p>
                <p class="text-slate-500">{{ 'calculator.rulesCard.ashabulFurudh.description' | translate }}</p>
              </div>
              <div class="rounded-lg border border-slate-200 bg-slate-50 p-3">
                <p class="font-semibold text-slate-800">{{ 'calculator.rulesCard.asabah.title' | translate }}</p>
                <p class="text-slate-500">{{ 'calculator.rulesCard.asabah.description' | translate }}</p>
              </div>
              <div class="rounded-lg border border-slate-200 bg-slate-50 p-3">
                <p class="font-semibold text-slate-800">{{ 'calculator.rulesCard.hijab.title' | translate }}</p>
                <p class="text-slate-500">{{ 'calculator.rulesCard.hijab.description' | translate }}</p>
              </div>
              <div class="rounded-lg border border-slate-200 bg-slate-50 p-3">
                <p class="font-semibold text-slate-800">{{ 'calculator.rulesCard.aul.title' | translate }}</p>
                <p class="text-slate-500">{{ 'calculator.rulesCard.aul.description' | translate }}</p>
              </div>
            </div>

            <div class="mt-4 rounded-xl border border-primary-100 bg-primary-50 p-3 text-sm leading-relaxed text-primary-700">
              {{ 'calculator.rulesCard.note' | translate }}
            </div>
          </app-card>
        </div>
      </div>

      @if (hasOutput()) {
        <div id="calculation-results" class="space-y-6 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm sm:p-5">
          <div class="flex items-center justify-between gap-3 border-b border-slate-200 pb-3">
            <h2 class="text-lg font-semibold text-slate-800">{{ 'calculator.outputSection.title' | translate }}</h2>
            <p class="text-xs text-slate-500">{{ 'calculator.outputSection.subtitle' | translate }}</p>
          </div>

          @if (error$ | async; as error) {
            <app-alert type="error" [message]="error.message" [dismissible]="true" (close)="clearError()" />
          }

          @if (isLoading$ | async) {
            <app-card customClass="p-6">
              <app-loading [message]="'calculator.loadingMessage' | translate" />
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
                <p class="text-sm text-slate-500">{{ 'calculator.noResults' | translate }}</p>
              </app-card>
            }
          }

          <div class="flex flex-wrap items-center justify-end gap-2 border-t border-slate-200 pt-4">
            <app-button variant="secondary" (click)="onExport('json')" [disabled]="!(currentCalculation$ | async)">{{ 'calculator.shareButtons.json' | translate }}</app-button>
            <app-button variant="primary" (click)="onPrint()" [disabled]="!(currentCalculation$ | async)">{{ 'calculator.shareButtons.result' | translate }}</app-button>
          </div>
        </div>
      }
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

  // Observable to determine if output section should be shown
  readonly hasOutput$ = combineLatest([
    this.currentCalculation$,
    this.isLoading$,
    this.error$
  ]).pipe(
    map(([calculation, isLoading, error]) => {
      return !!(calculation || isLoading || error);
    })
  );

  // Track if we should show output
  private _hasOutput = false;

  ngOnInit(): void {
    // Watch for calculation changes to scroll to results
    const scrollSub = this.currentCalculation$.subscribe(calculation => {
      if (calculation) {
        // Scroll to results after a short delay to ensure DOM is updated
        setTimeout(() => this.scrollToResults(), 100);
      }
    });
    this.subscriptions.push(scrollSub);

    // Watch for output visibility state
    const outputSub = this.hasOutput$.subscribe(hasOutput => {
      this._hasOutput = hasOutput;
    });
    this.subscriptions.push(outputSub);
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

  hasOutput(): boolean {
    return this._hasOutput;
  }

  calculate(): void {
    if (!this.canCalculate()) {
      return;
    }

    this.isCalculating = true;

    // Convert UI heirs to individual heir format
    const individualHeirs = this.convertToIndividualHeirs(this.selectedHeirs);

    this.stateService.calculate(
      {
        estate_amount: this.estateData.estate_amount,
        debt: this.estateData.debt || 0,
        will_amount: this.estateData.will_amount || 0,
      },
      { individual_heirs: individualHeirs }
    ).subscribe({
      next: () => {
        this.isCalculating = false;
        this.toastService.success('calculator.calculationSuccess');
      },
      error: (err: any) => {
        this.isCalculating = false;
        this.toastService.error('calculator.calculationError');
      },
    });
  }

  /**
   * Convert UI heir format to individual heir API format
   * Expands counts into individual entries with names
   */
  private convertToIndividualHeirs(uiHeirs: UiHeirInput[]): any[] {
    const individualHeirs: any[] = [];
    for (const uiHeir of uiHeirs) {
      for (let i = 0; i < uiHeir.count; i++) {
        individualHeirs.push({
          heir_type: this.mapUiHeirTypeToApiType(uiHeir.type),
          name: uiHeir.names && uiHeir.names[i] ? uiHeir.names[i] : undefined,
          birth_order: i + 1,
        });
      }
    }
    return individualHeirs;
  }

  /**
   * Map UI heir type to API heir type
   */
  private mapUiHeirTypeToApiType(uiType: string): string {
    const typeMap: Record<string, string> = {
      'husband': 'Husband',
      'wife': 'Wife',
      'son': 'Son',
      'daughter': 'Daughter',
      'father': 'Father',
      'mother': 'Mother',
      'paternal_grandfather': 'PaternalGrandfather',
      'full_sister': 'FullSister',
      'paternal_half_sister': 'PaternalHalfSister',
      'maternal_half_sibling': 'MaternalBrother', // Default to brother for mixed
    };
    return typeMap[uiType] || uiType;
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
            this.toastService.error('export.failed');
          },
        });
      } else if (format === 'csv') {
        this.stateService.exportCalculationAsCsv(calculation.id).subscribe({
          next: (blob: Blob) => {
            this.downloadBlob(blob, `faraidh-calculation-${calculation.id}.csv`, 'text/csv');
          },
          error: (err: any) => {
            this.toastService.error('export.failed');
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
