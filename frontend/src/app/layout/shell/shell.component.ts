import { Component } from '@angular/core';
import { RouterOutlet } from '@angular/router';
import { SidebarComponent } from '../sidebar/sidebar.component';
import { ToastContainerComponent } from '../../shared/components';

@Component({
  selector: 'app-shell',
  standalone: true,
  imports: [RouterOutlet, SidebarComponent, ToastContainerComponent],
  template: `
    <div class="min-h-screen bg-slate-100/80">
      <div class="mx-auto flex max-w-[1440px] gap-6 px-5 py-8 lg:px-8">
        <app-sidebar />
        <main class="min-w-0 flex-1">
          <router-outlet />
        </main>
      </div>
    </div>
    <app-toast-container />
  `,
})
export class ShellComponent {}
