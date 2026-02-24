import { ApplicationConfig, provideBrowserGlobalErrorListeners, importProvidersFrom } from '@angular/core';
import { provideRouter, withComponentInputBinding, withViewTransitions } from '@angular/router';
import {
  provideHttpClient,
  withInterceptorsFromDi,
  withFetch,
} from '@angular/common/http';
import {
  TranslateLoader,
  TranslateModule,
} from '@ngx-translate/core';
import { HttpClient } from '@angular/common/http';
import { Observable, of } from 'rxjs';
import { map } from 'rxjs/operators';

import { routes } from './app.routes';
import { httpErrorInterceptor, httpLoggingInterceptor } from './core/interceptors';
import { environment } from '../environments/environment';

/**
 * Custom translation loader that loads JSON files via HTTP
 */
export class CustomTranslateLoader implements TranslateLoader {
  constructor(private http: HttpClient) {}

  getTranslation(lang: string): Observable<any> {
    return this.http.get(`/i18n/${lang}.json`);
  }
}

/**
 * Factory function to create the custom loader
 */
export function createTranslateLoader(http: HttpClient): TranslateLoader {
  return new CustomTranslateLoader(http);
}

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
    importProvidersFrom(
      TranslateModule.forRoot({
        fallbackLang: 'id',
        loader: {
          provide: TranslateLoader,
          useFactory: createTranslateLoader,
          deps: [HttpClient],
        },
      })
    ),
    // Provide environment for injection
    { provide: 'ENVIRONMENT', useValue: environment },
  ],
};
