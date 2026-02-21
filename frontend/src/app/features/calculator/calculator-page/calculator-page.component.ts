import { Component, inject, effect } from '@angular/core';
import { CommonModule } from '@angular/common';
import { ReactiveFormsModule } from '@angular/forms';
import { Router } from '@angular/router';

import { FaraidhApiService, CalculatorStateService, ToastNotificationService } from '../../../core';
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
    <div class="max-w-7xl mx-auto">
      <div class="mb-6">
        <h1 class="text-2xl font-semibold text-gray-900">Faraidh Calculator</h1>
        <p class="text-sm text-gray-500 mt-1">
          Calculate Islamic inheritance distribution according to Sharia law
        </p>
      </div>

      <div class="grid grid-cols-12 gap-6">
        <!-- Left Column: Input Forms -->
        <div class="col-span-12 lg:col-span-4 space-y-6">
          <app-card title="Estate Information">
            <app-estate-form
              (valueChanges)="onEstateChange($event)"
              (formValid)="onFormValidityChange($event)"
            />
          </app-card>

          <app-card title="Heirs">
            <app-heir-selector (heirsChange)="onHeirsChange($event)" />
          </app-card>

          <div class="flex gap-3">
            <app-button
              variant="primary"
              (click)="calculate()"
              [disabled]="!canCalculate()"
              [loading]="isLoading()"
              class="flex-1"
            >
              Calculate
            </app-button>
            <app-button variant="secondary" (click)="reset()" class="flex-1">
              Reset
            </app-button>
          </div>
        </div>

        <!-- Right Column: Results -->
        <div class="col-span-12 lg:col-span-8 space-y-6">
          @if (isLoading()) {
            <app-card>
              <app-loading message="Calculating inheritance distribution..." />
            </app-card>
          }

          @if (hasError()) {
            <app-alert type="error" [message]="errorMessage()" [dismissible]="true" (close)="clearError()" />
          }

          @if (showResult()) {
            <app-card>
              <app-result-table
                [distributions]="currentCalculation()!.heirs"
                [gross]="currentCalculation()!.estate.gross"
                [net]="currentCalculation()!.estate.net"
                [debt]="currentCalculation()!.estate.debt"
                [will]="currentCalculation()!.estate.will"
                (print)="onPrint()"
                (exportJson)="onExport('json')"
                (exportCsv)="onExport('csv')"
              />
            </app-card>

            <app-card>
              <app-explanation-panel
                [distributions]="currentCalculation()!.heirs"
                [warnings]="currentCalculation()!.warnings"
                [hasAul]="currentCalculation()!.has_aul"
              />
            </app-card>
          }
        </div>
      </div>
    </div>
  `,
})
export class CalculatorPageComponent {
  private readonly stateService = inject(CalculatorStateService);
  private readonly toastService = inject(ToastNotificationService);
  private readonly router = inject(Router);

  estateData: EstateData = {
    estate_amount: 0,
    debt: 0,
    will_amount: 0,
  };

  selectedHeirs: UiHeirInput[] = [];
  isEstateFormValid = false;

  // Getter methods for template (sync access to state)
  currentCalculation() {
    return this.stateService.getCurrentCalculation();
  }

  isLoading(): boolean {
    return this.stateService.isLoading().calculating;
  }

  hasError(): boolean {
    return this.stateService.getError() !== null;
  }

  errorMessage(): string {
    return this.stateService.getError()?.message || '';
  }

  showResult(): boolean {
    return this.stateService.getCurrentCalculation() !== null;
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
      !this.isLoading()
    );
  }

  calculate(): void {
    if (!this.canCalculate()) {
      return;
    }

    this.stateService.calculate(
      {
        estate_amount: this.estateData.estate_amount,
        debt: this.estateData.debt || 0,
        will_amount: this.estateData.will_amount || 0,
      },
      this.selectedHeirs as any
    ).subscribe({
      next: () => {
        this.toastService.success('Calculation completed successfully!');
      },
      error: (err: any) => {
        this.toastService.error(err.message || 'Failed to calculate inheritance. Please try again.');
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
    const calculation = this.stateService.getCurrentCalculation();
    if (!calculation) {
      return;
    }

    if (format === 'json') {
      this.stateService.exportCalculationAsJson(calculation.id).subscribe({
        next: (blob: Blob) => {
          this.downloadBlob(blob, `faraidh-calculation-${calculation.id}.json`, 'application/json');
        },
        error: (err: any) => {
          this.toastService.error(err.message || 'Failed to export calculation.');
        },
      });
    } else if (format === 'csv') {
      this.stateService.exportCalculationAsCsv(calculation.id).subscribe({
        next: (blob: Blob) => {
          this.downloadBlob(blob, `faraidh-calculation-${calculation.id}.csv`, 'text/csv');
        },
        error: (err: any) => {
          this.toastService.error(err.message || 'Failed to export calculation.');
        },
      });
    }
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
