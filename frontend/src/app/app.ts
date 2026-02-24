import { Component, inject, OnInit } from '@angular/core';
import { RouterOutlet } from '@angular/router';
import { TranslateService } from '@ngx-translate/core';

@Component({
  selector: 'app-root',
  imports: [RouterOutlet],
  templateUrl: './app.html',
  styleUrl: './app.css'
})
export class App implements OnInit {
  private readonly translateService = inject(TranslateService);

  ngOnInit(): void {
    // Initialize translate service
    this.translateService.addLangs(['en', 'id']);

    // Get language from localStorage or use default
    const savedLang = localStorage.getItem('appLanguage') || 'id';
    this.translateService.use(savedLang);
  }
}
