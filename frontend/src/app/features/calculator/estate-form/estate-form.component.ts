import { Component, input, output, model } from '@angular/core';
import { ReactiveFormsModule, FormBuilder, FormGroup, Validators } from '@angular/forms';
import { InputComponent } from '../../../shared/components';

export interface EstateData {
  estate_amount: number;
  debt: number;
  will_amount: number;
}

@Component({
  selector: 'app-estate-form',
  standalone: true,
  imports: [ReactiveFormsModule, InputComponent],
  template: `
    <div class="space-y-4">
      <h3 class="text-base font-semibold text-gray-900 mb-4">Estate Information</h3>

      <form [formGroup]="form" (ngSubmit)="onSubmit()">
        <app-input
          label="Total Estate Amount"
          type="number"
          placeholder="Enter total estate value"
          formControlName="estate_amount"
          [error]="errors['estate_amount']"
          hint="The total value of the estate"
        />

        <app-input
          label="Debt"
          type="number"
          placeholder="Enter debt amount"
          formControlName="debt"
          [error]="errors['debt']"
          hint="Outstanding debts to be deducted"
        />

        <app-input
          label="Will/Bequest Amount"
          type="number"
          placeholder="Enter will amount"
          formControlName="will_amount"
          [error]="errors['will_amount']"
          hint="Maximum 1/3 of net estate (after debt)"
        />

        @if (willLimitWarning()) {
          <div class="text-xs text-warning-500 bg-yellow-50 p-2 rounded">
            ⚠️ {{ willLimitWarning() }}
          </div>
        }
      </form>
    </div>
  `,
})
export class EstateFormComponent {
  readonly valueChanges = output<EstateData>();
  readonly formValid = output<boolean>();

  form: FormGroup;

  errors: Record<string, string> = {};

  constructor(private fb: FormBuilder) {
    this.form = this.fb.group({
      estate_amount: [0, [Validators.required, Validators.min(0)]],
      debt: [0, [Validators.min(0)]],
      will_amount: [0, [Validators.min(0)]],
    });

    this.form.valueChanges.subscribe(() => {
      this.updateErrors();
      this.valueChanges.emit(this.form.value as EstateData);
      this.formValid.emit(this.form.valid);
    });
  }

  private updateErrors(): void {
    const estate = this.form.get('estate_amount');
    const debt = this.form.get('debt');
    const will = this.form.get('will_amount');

    this.errors = {
      estate_amount:
        estate?.invalid && estate?.touched
          ? 'Estate amount must be a positive number'
          : '',
      debt:
        debt?.invalid && debt?.touched ? 'Debt cannot be negative' : '',
      will_amount:
        will?.invalid && will?.touched ? 'Will amount cannot be negative' : '',
    };
  }

  willLimitWarning(): string {
    const estate = this.form.get('estate_amount')?.value || 0;
    const debt = this.form.get('debt')?.value || 0;
    const will = this.form.get('will_amount')?.value || 0;

    const netEstate = estate - debt;
    const maxWill = Math.floor(netEstate / 3);

    if (will > maxWill && maxWill > 0) {
      return `Will exceeds maximum of 1/3 net estate (max: ${maxWill})`;
    }
    return '';
  }

  onSubmit(): void {
    if (this.form.valid) {
      this.valueChanges.emit(this.form.value as EstateData);
    }
  }

  getEstateData(): EstateData {
    return this.form.value as EstateData;
  }

  isFormValid(): boolean {
    return this.form.valid && !this.willLimitWarning();
  }
}
