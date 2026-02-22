import { Component, output } from '@angular/core';
import { AbstractControl, FormBuilder, FormGroup, ReactiveFormsModule, ValidationErrors, Validators } from '@angular/forms';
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
      <form [formGroup]="form" (ngSubmit)="onSubmit()">
        <app-input
          label="Total Harta Meninggal (Rp)"
          type="number"
          placeholder="Contoh: 1000000000"
          formControlName="estate_amount"
          [error]="errors['estate_amount']"
          hint="Total aset pewaris sebelum pengurangan"
        />

        <app-input
          label="Hutang Meninggal"
          type="number"
          placeholder="Masukkan total hutang"
          formControlName="debt"
          [error]="errors['debt']"
          hint="Hutang dibayarkan sebelum pembagian"
        />

        <app-input
          label="Wasiat Meninggal"
          type="number"
          placeholder="Maksimal 1/3 setelah hutang"
          formControlName="will_amount"
          [error]="errors['will_amount']"
          hint="Wasiat berlaku maksimal sepertiga"
        />

        <div class="rounded-lg border border-slate-200 bg-slate-50 p-3 text-sm">
          <div class="flex items-center justify-between text-slate-600">
            <span>Harta Dibagi</span>
            <span class="font-semibold text-slate-900">{{ toCurrency(netEstate()) }}</span>
          </div>
          <div class="mt-1 flex items-center justify-between text-xs text-slate-500">
            <span>Total Porsi</span>
            <span [class.text-emerald-600]="!willLimitWarning()" [class.text-amber-600]="!!willLimitWarning()">
              {{ willLimitWarning() ? 'Perlu koreksi wasiat' : 'Aman' }}
            </span>
          </div>
        </div>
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
    }, { validators: this.willLimitValidator });

    this.form.valueChanges.subscribe(() => {
      this.updateErrors();
      this.valueChanges.emit(this.getEstateData());
      this.formValid.emit(this.form.valid);
    });

    this.updateErrors();
    this.valueChanges.emit(this.getEstateData());
    this.formValid.emit(this.form.valid);
  }

  private willLimitValidator = (control: AbstractControl): ValidationErrors | null => {
    const estate = Number(control.get('estate_amount')?.value || 0);
    const debt = Number(control.get('debt')?.value || 0);
    const will = Number(control.get('will_amount')?.value || 0);

    const balanceAfterDebt = Math.max(0, estate - debt);
    const maxWill = balanceAfterDebt / 3;

    if (will > maxWill && maxWill >= 0) {
      return { willExceedsLimit: true };
    }

    return null;
  };

  private updateErrors(): void {
    const estate = this.form.get('estate_amount');
    const debt = this.form.get('debt');
    const will = this.form.get('will_amount');

    this.errors = {
      estate_amount:
        estate?.invalid && estate?.touched
          ? 'Total harta tidak boleh negatif'
          : '',
      debt:
        debt?.invalid && debt?.touched ? 'Hutang tidak boleh negatif' : '',
      will_amount:
        will?.invalid && will?.touched
          ? 'Wasiat tidak boleh negatif'
          : this.form.errors?.['willExceedsLimit']
            ? this.willLimitWarning()
            : '',
    };
  }

  willLimitWarning(): string {
    const estate = Number(this.form.get('estate_amount')?.value || 0);
    const debt = Number(this.form.get('debt')?.value || 0);
    const will = Number(this.form.get('will_amount')?.value || 0);

    const netEstate = Math.max(0, estate - debt);
    const maxWill = Math.floor(netEstate / 3);

    if (will > maxWill && maxWill > 0) {
      return `Wasiat melebihi batas 1/3 (maks: ${this.toCurrency(maxWill)})`;
    }
    return '';
  }

  netEstate(): number {
    const estate = Number(this.form.get('estate_amount')?.value || 0);
    const debt = Number(this.form.get('debt')?.value || 0);
    const will = Number(this.form.get('will_amount')?.value || 0);
    return Math.max(0, estate - debt - will);
  }

  toCurrency(amount: number): string {
    return new Intl.NumberFormat('id-ID', {
      style: 'currency',
      currency: 'IDR',
      minimumFractionDigits: 0,
      maximumFractionDigits: 0,
    }).format(amount || 0);
  }

  onSubmit(): void {
    if (this.form.valid) {
      this.valueChanges.emit(this.getEstateData());
    }
  }

  getEstateData(): EstateData {
    return {
      estate_amount: Number(this.form.get('estate_amount')?.value || 0),
      debt: Number(this.form.get('debt')?.value || 0),
      will_amount: Number(this.form.get('will_amount')?.value || 0),
    };
  }

  isFormValid(): boolean {
    return this.form.valid;
  }
}
