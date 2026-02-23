import { Component } from '@angular/core';
import { CardComponent } from '../../shared/components';

@Component({
  selector: 'app-about-page',
  standalone: true,
  imports: [CardComponent],
  template: `
    <div class="mx-auto max-w-6xl space-y-6">
      <div class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm sm:p-6">
        <p class="text-xs font-semibold uppercase tracking-[0.18em] text-slate-400">Tentang</p>
        <h1 class="mt-1 text-3xl font-semibold text-slate-800">About FaraidhCalc</h1>
        <p class="mt-2 max-w-3xl text-sm text-slate-500">
          Platform perhitungan waris Islam berbasis kaidah faraidh untuk membantu proses analisis secara cepat,
          terstruktur, dan dapat ditinjau.
        </p>
      </div>

      <app-card customClass="p-6 sm:p-7">
        <div class="space-y-7">
          <section>
            <h2 class="text-2xl font-semibold text-slate-800">Islamic Inheritance Calculator</h2>
            <p class="mt-3 max-w-4xl leading-relaxed text-slate-600">
              FaraidhCalc is a tool for calculating Islamic inheritance (faraidh) according to Sharia law based on the
              Quran and Sunnah.
            </p>
          </section>

          <section class="grid gap-4 lg:grid-cols-2">
            <div class="rounded-xl border border-slate-200 bg-slate-50 p-4">
              <h3 class="text-base font-semibold text-slate-800">Features</h3>
              <ul class="mt-3 space-y-2 text-sm text-slate-600">
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>Accurate calculation based on Quranic verses</span>
                </li>
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>Support for all primary heir types</span>
                </li>
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>Fraction-based calculations (no floating-point errors)</span>
                </li>
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>Fiqh explanations for each distribution</span>
                </li>
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>Quranic verse references</span>
                </li>
              </ul>
            </div>

            <div class="rounded-xl border border-slate-200 bg-slate-50 p-4">
              <h3 class="text-base font-semibold text-slate-800">Technical Stack</h3>
              <ul class="mt-3 space-y-2 text-sm text-slate-600">
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>Frontend: Angular + Tailwind CSS</span>
                </li>
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>Backend: Rust + Axum</span>
                </li>
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>Database: MySQL</span>
                </li>
              </ul>
            </div>
          </section>

          <section class="rounded-xl border border-amber-200 bg-amber-50 p-4">
            <h3 class="text-base font-semibold text-amber-800">Disclaimer</h3>
            <p class="mt-2 text-sm leading-relaxed text-amber-700">
              This tool is for educational and informational purposes only. For legal matters, please consult with a
              qualified Islamic scholar or legal professional.
            </p>
          </section>

          <div class="border-t border-slate-200 pt-5 text-xs text-slate-500">
            <p>Day 5 Implementation — Angular UI</p>
          </div>
        </div>
      </app-card>
    </div>
  `,
})
export class AboutPageComponent {}
