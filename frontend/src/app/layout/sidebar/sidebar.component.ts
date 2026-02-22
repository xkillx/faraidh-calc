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
    <aside class="w-[280px] shrink-0 rounded-2xl border border-slate-200 bg-white shadow-sm overflow-hidden">
      <div class="bg-gradient-to-r from-primary-900 to-primary-700 px-5 py-6 text-white">
        <h1 class="text-2xl font-semibold tracking-tight">FaraidhCalc</h1>
        <p class="mt-1 text-xs text-slate-200">Islamic Inheritance Engine</p>
      </div>

      <nav class="p-4">
        <p class="px-2 text-xs font-semibold uppercase tracking-wide text-slate-400">Navigasi</p>
        <ul class="mt-2 space-y-1.5">
          @for (item of navItems(); track item.path) {
            <li>
              <a
                [routerLink]="item.path"
                routerLinkActive="bg-primary-50 text-primary-900 border-primary-200"
                class="flex items-center gap-3 rounded-lg border border-transparent px-3 py-2.5 text-sm text-slate-600 transition-colors hover:bg-slate-50"
              >
                <span class="text-base">{{ item.icon }}</span>
                <span>{{ item.label }}</span>
              </a>
            </li>
          }
        </ul>
      </nav>

      <div class="mx-4 mb-4 rounded-lg border border-success-500/20 bg-emerald-50 px-3 py-2 text-xs text-emerald-700">
        <p class="font-medium">Sesuai Syariah</p>
        <p class="mt-0.5 text-emerald-600">Perhitungan otomatis berbasis kaidah faraidh.</p>
      </div>
    </aside>
  `,
})
export class SidebarComponent {
  navItems = input<NavItem[]>([
    { path: '/calculator', label: 'Dashboard', icon: '⌂' },
    { path: '/history', label: 'Riwayat', icon: '🕘' },
    { path: '/about', label: 'Tentang', icon: 'ⓘ' },
  ]);
}
