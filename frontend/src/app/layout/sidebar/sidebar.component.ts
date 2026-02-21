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
    <aside class="w-72 h-screen bg-primary-900 text-white flex flex-col fixed left-0 top-0">
      <div class="p-6 border-b border-primary-700">
        <h1 class="text-xl font-bold tracking-tight">FaraidhCalc</h1>
        <p class="text-xs text-primary-300 mt-1">Islamic Inheritance Calculator</p>
      </div>

      <nav class="flex-1 p-4">
        <ul class="space-y-2">
          @for (item of navItems(); track item.path) {
            <li>
              <a
                [routerLink]="item.path"
                routerLinkActive="bg-primary-800 text-white"
                [class.text-primary-300]="!isCurrentRoute(item.path)"
                class="flex items-center gap-3 px-4 py-3 rounded-lg transition-colors hover:bg-primary-800"
              >
                <span class="text-lg">{{ item.icon }}</span>
                <span>{{ item.label }}</span>
              </a>
            </li>
          }
        </ul>
      </nav>

      <div class="p-4 border-t border-primary-700 text-xs text-primary-400">
        <p>Day 5 — Angular UI</p>
      </div>
    </aside>
  `,
})
export class SidebarComponent {
  navItems = input<NavItem[]>([
    { path: '/calculator', label: 'Calculator', icon: '🧮' },
    { path: '/history', label: 'History', icon: '📜' },
    { path: '/about', label: 'About', icon: 'ℹ️' },
  ]);

  isCurrentRoute(path: string): boolean {
    return typeof window !== 'undefined' && window.location.pathname === path;
  }
}
