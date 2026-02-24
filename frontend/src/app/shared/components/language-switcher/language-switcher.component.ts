import { Component, inject, OnInit, OnDestroy } from '@angular/core';
import { TranslateService } from '@ngx-translate/core';
import { CommonModule } from '@angular/common';

@Component({
  selector: 'app-language-switcher',
  standalone: true,
  imports: [CommonModule],
  template: `
    <button
      (click)="toggleLanguage()"
      class="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-xs font-medium text-slate-700 transition-colors hover:bg-slate-50 hover:border-slate-400"
      [title]="'Switch to ' + (currentLang === 'id' ? 'English' : 'Bahasa Indonesia')"
    >
      <span class="text-base">{{ currentLang === 'id' ? '🇮🇩' : '🇬🇧' }}</span>
      <span class="font-semibold">{{ currentLang === 'id' ? 'ID' : 'EN' }}</span>
    </button>
  `,
})
export class LanguageSwitcherComponent implements OnInit, OnDestroy {
  private readonly translateService = inject(TranslateService);

  currentLang: string = 'id';

  ngOnInit(): void {
    // Get current language
    this.currentLang = this.translateService.currentLang || 'id';

    // Subscribe to language changes
    this.translateService.onLangChange.subscribe((event) => {
      this.currentLang = event.lang;
    });
  }

  ngOnDestroy(): void {
    // Cleanup is handled automatically by RxJS
  }

  toggleLanguage(): void {
    const newLang = this.currentLang === 'id' ? 'en' : 'id';
    this.translateService.use(newLang);
    localStorage.setItem('appLanguage', newLang);
    this.currentLang = newLang;
  }
}
