import { Component, output, inject } from '@angular/core';
import { AbstractControl, FormBuilder, FormGroup, ReactiveFormsModule, ValidationErrors, Validators } from '@angular/forms';
import { InputComponent } from '../../../shared/components';
import { TranslateModule, TranslateService } from '@ngx-translate/core';

export interface EstateData {
  estate_amount: number;
  debt: number;
  will_amount: number;
}

@Component({
  selector: 'app-estate-form',
  standalone: true,
  imports: [ReactiveFormsModule, InputComponent, TranslateModule],
  template: `
    <div class="space-y-4">
      <form [formGroup]="form" (ngSubmit)="onSubmit()">
        <div class="space-y-4 rounded-xl border border-slate-200 bg-slate-50/60 p-4">
          <div class="flex items-center justify-between">
            <h4 class="text-sm font-semibold text-slate-800">{{ 'estateForm.sectionTitle' | translate }}</h4>
            <span class="rounded-full bg-white px-2.5 py-1 text-[11px] font-medium text-slate-500">{{ 'estateForm.currencyBadge' | translate }}</span>
          </div>

          <app-input
            [label]="'estateForm.totalEstate.label' | translate"
            type="number"
            [placeholder]="'estateForm.totalEstate.placeholder' | translate"
            formControlName="estate_amount"
            [error]="errors['estate_amount']"
            [hint]="'estateForm.totalEstate.hint' | translate"
          />

          <app-input
            [label]="'estateForm.debt.label' | translate"
            type="number"
            [placeholder]="'estateForm.debt.placeholder' | translate"
            formControlName="debt"
            [error]="errors['debt']"
            [hint]="'estateForm.debt.hint' | translate"
          />

          <app-input
            [label]="'estateForm.will.label' | translate"
            type="number"
            [placeholder]="'estateForm.will.placeholder' | translate"
            formControlName="will_amount"
            [error]="errors['will_amount']"
            [hint]="'estateForm.will.hint' | translate"
          />

          <div class="rounded-lg border border-slate-200 bg-white p-3 text-sm">
            <div class="flex items-center justify-between text-slate-600">
              <span>{{ 'estateForm.summary.willLimit' | translate }}</span>
              <span class="font-semibold text-slate-800">{{ toCurrency(maxWillAmount()) }}</span>
            </div>
            <div class="mt-1 flex items-center justify-between text-slate-600">
              <span>{{ 'estateForm.summary.netEstate' | translate }}</span>
              <span class="font-semibold text-slate-900">{{ toCurrency(netEstate()) }}</span>
            </div>
            <span class="mt-2 inline-flex rounded-full px-2 py-0.5 text-xs"
              [class.bg-emerald-100]="!willLimitWarning()"
              [class.text-emerald-700]="!willLimitWarning()"
              [class.bg-amber-100]="!!willLimitWarning()"
              [class.text-amber-700]="!!willLimitWarning()"
            >
              {{ willLimitWarning() ? ('estateForm.summary.warningStatus' | translate) : ('estateForm.summary.safeStatus' | translate) }}
            </span>
          </div>
        </div>
      </form>
    </div>
  `,
})
export class EstateFormComponent {
  protected readonly translate = inject(TranslateService);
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
          ? this.translate.instant('estateForm.totalEstate.error')
          : '',
      debt:
        debt?.invalid && debt?.touched ? this.translate.instant('estateForm.debt.error') : '',
      will_amount:
        will?.invalid && will?.touched
          ? this.translate.instant('estateForm.will.error')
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
      return this.translate.instant('estateForm.will.limitError', { maxWill: this.toCurrency(maxWill) });
    }
    return '';
  }

  netEstate(): number {
    const estate = Number(this.form.get('estate_amount')?.value || 0);
    const debt = Number(this.form.get('debt')?.value || 0);
    const will = Number(this.form.get('will_amount')?.value || 0);
    return Math.max(0, estate - debt - will);
  }

  maxWillAmount(): number {
    const estate = Number(this.form.get('estate_amount')?.value || 0);
    const debt = Number(this.form.get('debt')?.value || 0);
    return Math.floor(Math.max(0, estate - debt) / 3);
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
