import { Routes } from '@angular/router';
import { ShellComponent } from './layout';

export const routes: Routes = [
  {
    path: '',
    component: ShellComponent,
    children: [
      {
        path: '',
        redirectTo: '/calculator',
        pathMatch: 'full',
      },
      {
        path: 'calculator',
        loadComponent: () =>
          import('./features/calculator').then((m) => m.CalculatorPageComponent),
      },
      {
        path: 'history',
        loadComponent: () =>
          import('./features/history/history-page.component').then(
            (m) => m.HistoryPageComponent
          ),
      },
      {
        path: 'about',
        loadComponent: () =>
          import('./features/about/about-page.component').then(
            (m) => m.AboutPageComponent
          ),
      },
    ],
  },
];
