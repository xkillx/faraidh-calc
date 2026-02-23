import { Component, input } from '@angular/core';
import { RouterLink, RouterLinkActive } from '@angular/router';

interface NavItem {
  path: string;
  label: string;
  icon: string;
}

@Component({
  selector: 'app-sidebar',
  standalone: true,
  imports: [RouterLink, RouterLinkActive],
  template: `
    <aside class="w-full shrink-0 overflow-hidden rounded-3xl border border-slate-200 bg-white shadow-sm lg:sticky lg:top-8 lg:w-[288px]">
      <div class="bg-gradient-to-br from-primary-900 via-primary-800 to-primary-700 px-6 py-7 text-white">
        <div class="inline-flex items-center rounded-full border border-white/20 bg-white/10 px-2.5 py-1 text-[11px] font-semibold uppercase tracking-wide text-slate-100">
          Islamic Inheritance Engine
        </div>
        <h1 class="mt-3 text-3xl font-semibold tracking-tight">FaraidhCalc</h1>
        <p class="mt-1 text-sm text-slate-200">Kalkulator waris syariah yang cepat dan transparan.</p>
      </div>

      <nav class="px-4 py-5">
        <p class="px-3 text-xs font-semibold uppercase tracking-[0.16em] text-slate-400">Navigasi</p>
        <ul class="mt-3 space-y-1.5">
          @for (item of navItems(); track item.path) {
            <li>
              <a
                [routerLink]="item.path"
                routerLinkActive="border-primary-200 bg-primary-50 text-primary-900"
                class="group flex items-center gap-3 rounded-xl border border-transparent px-3 py-2.5 text-sm font-medium text-slate-600 transition-colors hover:border-slate-200 hover:bg-slate-50"
              >
                <span class="grid size-7 place-items-center rounded-lg bg-slate-100 text-sm text-slate-500 transition-colors group-hover:bg-slate-200 group-hover:text-slate-700">{{ item.icon }}</span>
                <span>{{ item.label }}</span>
              </a>
            </li>
          }
        </ul>
      </nav>

      <div class="mx-4 mb-4 rounded-2xl border border-success-500/25 bg-emerald-50 px-4 py-3 text-sm text-emerald-700">
        <p class="font-semibold">Sesuai Syariah</p>
        <p class="mt-1 leading-relaxed text-emerald-600">Perhitungan otomatis berbasis kaidah faraidh dengan aturan yang dapat ditinjau di hasil kalkulasi.</p>
      </div>
    </aside>
  `,
})
export class SidebarComponent {
  navItems = input<NavItem[]>([
    { path: '/calculator', label: 'Dashboard', icon: '⌂' },
    { path: '/history', label: 'Riwayat', icon: '◷' },
    { path: '/about', label: 'Tentang', icon: 'i' },
  ]);
}
