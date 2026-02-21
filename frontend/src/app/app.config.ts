import { ApplicationConfig, provideBrowserGlobalErrorListeners } from '@angular/core';
import { provideRouter, withComponentInputBinding, withViewTransitions } from '@angular/router';
import {
  provideHttpClient,
  withInterceptorsFromDi,
  withFetch,
} from '@angular/common/http';

import { routes } from './app.routes';
import { httpErrorInterceptor, httpLoggingInterceptor } from './core/interceptors';
import { environment } from '../environments/environment';

/**
 * Functional HTTP providers
 * This registers the functional interceptors
 */
export const httpProviders = [
  provideHttpClient(
    withFetch(),
    withInterceptorsFromDi(),
  ),
];

export const appConfig: ApplicationConfig = {
  providers: [
    provideBrowserGlobalErrorListeners(),
    provideRouter(routes, withComponentInputBinding(), withViewTransitions()),
    ...httpProviders,
    // Provide environment for injection
    { provide: 'ENVIRONMENT', useValue: environment },
  ],
};
