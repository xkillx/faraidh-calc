import { Component, input, model, forwardRef, signal } from '@angular/core';
import { ControlValueAccessor, NG_VALUE_ACCESSOR, ReactiveFormsModule } from '@angular/forms';

@Component({
  selector: 'app-input',
  standalone: true,
  imports: [ReactiveFormsModule],
  providers: [
    {
      provide: NG_VALUE_ACCESSOR,
      useExisting: forwardRef(() => InputComponent),
      multi: true,
    },
  ],
  template: `
    <div class="flex flex-col gap-1">
      @if (label()) {
        <label [for]="id()" class="text-sm text-gray-600 font-medium">{{ label() }}</label>
      }
      <input
        [id]="id()"
        [type]="type()"
        [value]="value"
        [placeholder]="placeholder()"
        [disabled]="isDisabled()"
        (input)="onInput($event)"
        class="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary-800 focus:border-transparent disabled:bg-gray-100 disabled:cursor-not-allowed transition-shadow"
        [class.border-error-500]="error()"
      />
      @if (error()) {
        <span class="text-xs text-error-500">{{ error() }}</span> }
      @if (hint() && !error()) {
        <span class="text-xs text-gray-500">{{ hint() }}</span>
      }
    </div>
  `,
})
export class InputComponent implements ControlValueAccessor {
  id = input(`input-${Math.random().toString(36).substr(2, 9)}`);
  label = input('');
  type = input<'text' | 'number' | 'email' | 'password'>('text');
  placeholder = input('');
  disabled = input(false);
  error = input('');
  hint = input('');

  value = '';
  isDisabled = signal(false);
  onChange: (value: string) => void = () => {};
  onTouched: () => void = () => {};

  writeValue(value: string): void {
    this.value = value || '';
  }

  registerOnChange(fn: (value: string) => void): void {
    this.onChange = fn;
  }

  registerOnTouched(fn: () => void): void {
    this.onTouched = fn;
  }

  setDisabledState(isDisabled: boolean): void {
    this.isDisabled.set(isDisabled);
  }

  onInput(event: Event): void {
    const target = event.target as HTMLInputElement;
    this.value = target.value;
    this.onChange(this.value);
    this.onTouched();
  }
}
