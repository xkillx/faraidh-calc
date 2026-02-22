import { Component } from '@angular/core';
import { NgClass } from '@angular/common';
import { input } from '@angular/core';

@Component({
  selector: 'app-card',
  standalone: true,
  imports: [NgClass],
  template: `
    <div [ngClass]="'bg-white rounded-xl border border-gray-200 shadow-sm ' + customClass()">
      @if (title()) {
        <div class="mb-4">
          <h3 class="text-lg font-semibold text-gray-900">{{ title() }}</h3>
          @if (subtitle()) {
            <p class="text-sm text-gray-500 mt-1">{{ subtitle() }}</p>
          }
        </div>
      }
      <ng-content />
    </div>
  `,
})
export class CardComponent {
  readonly title = input('');
  readonly subtitle = input('');
  readonly customClass = input('p-6');
}
