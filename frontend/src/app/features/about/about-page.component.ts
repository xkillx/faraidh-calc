import { Component } from '@angular/core';
import { CardComponent } from '../../shared/components';

@Component({
  selector: 'app-about-page',
  standalone: true,
  imports: [CardComponent],
  template: `
    <div class="max-w-4xl mx-auto">
      <div class="mb-6">
        <h1 class="text-2xl font-semibold text-gray-900">About FaraidhCalc</h1>
      </div>

      <app-card>
        <div class="prose prose-sm max-w-none">
          <h3 class="text-lg font-semibold mb-4">Islamic Inheritance Calculator</h3>

          <p class="text-gray-700 mb-4">
            FaraidhCalc is a tool for calculating Islamic inheritance (faraidh) according to
            Sharia law based on the Quran and Sunnah.
          </p>

          <h4 class="text-md font-semibold mb-2">Features</h4>
          <ul class="list-disc list-inside text-gray-700 mb-4 space-y-1">
            <li>Accurate calculation based on Quranic verses</li>
            <li>Support for all primary heir types</li>
            <li>Fraction-based calculations (no floating-point errors)</li>
            <li>Fiqh explanations for each distribution</li>
            <li>Quranic verse references</li>
          </ul>

          <h4 class="text-md font-semibold mb-2">Technical Stack</h4>
          <ul class="list-disc list-inside text-gray-700 mb-4 space-y-1">
            <li>Frontend: Angular + Tailwind CSS</li>
            <li>Backend: Rust + Axum</li>
            <li>Database: MySQL</li>
          </ul>

          <h4 class="text-md font-semibold mb-2">Disclaimer</h4>
          <p class="text-gray-700 text-sm">
            This tool is for educational and informational purposes only. For legal matters,
            please consult with a qualified Islamic scholar or legal professional.
          </p>

          <div class="mt-6 pt-6 border-t border-gray-200 text-xs text-gray-500">
            <p>Day 5 Implementation — Angular UI</p>
          </div>
        </div>
      </app-card>
    </div>
  `,
})
export class AboutPageComponent {}
