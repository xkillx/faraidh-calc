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
        <h1 class="mt-1 text-3xl font-semibold text-slate-800">Tentang FaraidhCalc</h1>
        <p class="mt-2 max-w-3xl text-sm text-slate-500">
          Platform perhitungan waris Islam berbasis kaidah faraidh untuk membantu proses analisis secara cepat,
          terstruktur, dan dapat ditinjau.
        </p>
      </div>

      <app-card customClass="p-6 sm:p-7">
        <div class="space-y-7">
          <section>
            <h2 class="text-2xl font-semibold text-slate-800">Kalkulator Waris Islam</h2>
            <p class="mt-3 max-w-4xl leading-relaxed text-slate-600">
              FaraidhCalc adalah alat untuk menghitung waris Islam (faraidh) sesuai hukum syariah berdasarkan Al-Qur'an
              dan Sunnah.
            </p>
          </section>

          <section class="grid gap-4 lg:grid-cols-2">
            <div class="rounded-xl border border-slate-200 bg-slate-50 p-4">
              <h3 class="text-base font-semibold text-slate-800">Fitur</h3>
              <ul class="mt-3 space-y-2 text-sm text-slate-600">
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>Perhitungan akurat berdasarkan ayat-ayat Al-Qur'an</span>
                </li>
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>Mendukung semua jenis ahli waris utama</span>
                </li>
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>Perhitungan berbasis fraksi (tanpa galat floating-point)</span>
                </li>
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>Penjelasan fikih untuk setiap pembagian</span>
                </li>
                <li class="flex items-start gap-2">
                  <span class="mt-1 inline-block size-1.5 rounded-full bg-primary-700"></span>
                  <span>Rujukan ayat Al-Qur'an</span>
                </li>
              </ul>
            </div>

            <div class="rounded-xl border border-slate-200 bg-slate-50 p-4">
              <h3 class="text-base font-semibold text-slate-800">Tumpukan Teknologi</h3>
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
            <h3 class="text-base font-semibold text-amber-800">Penafian</h3>
            <p class="mt-2 text-sm leading-relaxed text-amber-700">
              Alat ini hanya untuk tujuan edukasi dan informasi. Untuk urusan hukum, silakan konsultasi dengan ulama
              atau profesional hukum yang kompeten.
            </p>
          </section>
        </div>
      </app-card>
    </div>
  `,
})
export class AboutPageComponent {}
