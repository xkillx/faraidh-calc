import { Component, inject, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { ReactiveFormsModule } from '@angular/forms';

import { FaraidhApiService, CalculationRequest, CalculationResponse, HeirInput } from '../../../core';
import { CardComponent, ButtonComponent, LoadingComponent, AlertComponent } from '../../../shared/components';
import { EstateFormComponent, EstateData } from '../estate-form';
import { HeirSelectorComponent } from '../heir-selector';
import { ResultTableComponent } from '../result-table';
import { ExplanationPanelComponent } from '../explanation-panel';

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
              [loading]="isCalculating"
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
          @if (isLoading) {
            <app-card>
              <app-loading message="Calculating inheritance distribution..." />
            </app-card>
          }

          @if (error()) {
            <app-alert type="error" [message]="error()!" [dismissible]="true" (close)="clearError()" />
          }

          @if (showResult()) {
            <app-card>
              <app-result-table
                [distributions]="calculationResult()!.distributions"
                [totalEstate]="calculationResult()!.estate_amount"
                [netEstate]="calculationResult()!.net_estate"
                [debt]="calculationResult()!.debt"
                [will]="calculationResult()!.will_amount"
                (print)="onPrint()"
                (export)="onExport()"
              />
            </app-card>

            <app-card>
              <app-explanation-panel
                [distributions]="calculationResult()!.distributions"
              />
            </app-card>
          }
        </div>
      </div>
    </div>
  `,
})
export class CalculatorPageComponent {
  private apiService = inject(FaraidhApiService);

  estateData: EstateData = {
    estate_amount: 0,
    debt: 0,
    will_amount: 0,
  };

  selectedHeirs: HeirInput[] = [];
  isEstateFormValid = false;
  isCalculating = false;
  isLoading = false;
  error = signal<string | null>(null);
  calculationResult = signal<CalculationResponse | null>(null);

  showResult(): boolean {
    return this.calculationResult() !== null && !this.isLoading;
  }

  onEstateChange(data: EstateData): void {
    this.estateData = data;
  }

  onHeirsChange(heirs: HeirInput[]): void {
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
    this.isLoading = true;
    this.error.set(null);

    const request: CalculationRequest = {
      estate_amount: this.estateData.estate_amount,
      debt: this.estateData.debt || undefined,
      will_amount: this.estateData.will_amount || undefined,
      heirs: this.selectedHeirs,
    };

    this.apiService.calculate(request).subscribe({
      next: (response: CalculationResponse) => {
        this.calculationResult.set(response);
        this.isCalculating = false;
        this.isLoading = false;
      },
      error: (err: any) => {
        this.error.set(err.message || 'Failed to calculate inheritance. Please try again.');
        this.isCalculating = false;
        this.isLoading = false;
      },
    });
  }

  reset(): void {
    this.estateData = {
      estate_amount: 0,
      debt: 0,
      will_amount: 0,
    };
    this.selectedHeirs = [];
    this.error.set(null);
    this.calculationResult.set(null);
  }

  clearError(): void {
    this.error.set(null);
  }

  onPrint(): void {
    window.print();
  }

  onExport(): void {
    if (!this.calculationResult()) {
      return;
    }

    this.apiService.exportCalculation(this.calculationResult()!.id, 'pdf').subscribe({
      next: (blob: Blob) => {
        const url = window.URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = `faraidh-calculation-${this.calculationResult()!.id}.pdf`;
        a.click();
        window.URL.revokeObjectURL(url);
      },
      error: (err: any) => {
        this.error.set(err.message || 'Failed to export calculation.');
      },
    });
  }
}
