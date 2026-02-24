import { Component } from '@angular/core';
import { CardComponent } from '../../shared/components';
import { TranslateModule } from '@ngx-translate/core';

@Component({
  selector: 'app-about-page',
  standalone: true,
  imports: [CardComponent, TranslateModule],
  template: `
    <div class="mx-auto max-w-6xl space-y-6">
      <div class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm sm:p-6">
        <p class="text-xs font-semibold uppercase tracking-[0.18em] text-slate-400">{{ 'about.title' | translate }}</p>
        <h1 class="mt-1 text-3xl font-semibold text-slate-800">{{ 'about.page' | translate }}</h1>
        <p class="mt-2 max-w-3xl text-sm text-slate-500">
          {{ 'about.subtitle' | translate }}
        </p>
      </div>

      <app-card customClass="p-6 sm:p-7">
        <div class="space-y-7">
          <section>
            <h2 class="text-2xl font-semibold text-slate-800">{{ 'about.calculatorSection.title' | translate }}</h2>
            <p class="mt-3 max-w-4xl leading-relaxed text-slate-600">
              {{ 'about.calculatorSection.description' | translate }}
            </p>
          </section>

          <section class="grid gap-4 lg:grid-cols-2">
            <div class="rounded-xl border border-slate-200 bg-slate-50 p-4">
              <h3 class="text-base font-semibold text-slate-800">{{ 'about.featuresSection.title' | translate }}</h3>
              <ul class="mt-3 space-y-2 text-sm text-slate-600">
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>{{ 'about.featuresSection.accurate' | translate }}</span>
                </li>
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>{{ 'about.featuresSection.allHeirs' | translate }}</span>
                </li>
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>{{ 'about.featuresSection.fractionBased' | translate }}</span>
                </li>
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>{{ 'about.featuresSection.explanations' | translate }}</span>
                </li>
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>{{ 'about.featuresSection.references' | translate }}</span>
                </li>
              </ul>
            </div>

            <div class="rounded-xl border border-slate-200 bg-slate-50 p-4">
              <h3 class="text-base font-semibold text-slate-800">{{ 'about.techStackSection.title' | translate }}</h3>
              <ul class="mt-3 space-y-2 text-sm text-slate-600">
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>{{ 'about.techStackSection.frontend' | translate }}</span>
                </li>
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>{{ 'about.techStackSection.backend' | translate }}</span>
                </li>
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>{{ 'about.techStackSection.database' | translate }}</span>
                </li>
              </ul>
            </div>
          </section>

          <section class="rounded-xl border border-amber-200 bg-amber-50 p-4">
            <h3 class="text-base font-semibold text-amber-800">{{ 'about.disclaimerSection.title' | translate }}</h3>
            <p class="mt-2 text-sm leading-relaxed text-amber-700">
              {{ 'about.disclaimerSection.description' | translate }}
            </p>
          </section>
        </div>
      </app-card>
    </div>
  `,
})
export class AboutPageComponent {}
