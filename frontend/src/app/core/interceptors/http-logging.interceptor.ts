import { HttpHandlerFn, HttpInterceptorFn, HttpRequest } from '@angular/common/http';
import { Observable } from 'rxjs';
import { tap } from 'rxjs/operators';

/**
 * HTTP Logging Interceptor
 * Logs HTTP requests and responses for debugging
 */
export const httpLoggingInterceptor: HttpInterceptorFn = (req, next) => {
  const started = Date.now();
  const { method, url, urlWithParams } = req;

  // Log request
  console.log(`🔵 [HTTP] ${method} ${urlWithParams}`);

  return next(req).pipe(
    tap({
      next: (event) => {
        const elapsed = Date.now() - started;
        console.log(`🟢 [HTTP] ${method} ${url} - ${elapsed}ms`);
      },
      error: (error) => {
        const elapsed = Date.now() - started;
        console.error(`🔴 [HTTP] ${method} ${url} - ${elapsed}ms - ${error.status}`);
      },
    })
  );
};
