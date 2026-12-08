<p align="center" dir="rtl">
  <a href="../index.html">
    <img src="../assets/cnaax-logo.png" alt="CNAAX — ممیزی و سخت‌سازی امنیت" width="420">
  </a>
</p>

<p align="center" dir="rtl">
  <strong>ویکی CNAAX</strong> ·
  <a href="../index.html">خانه</a> ·
  <a href="../FAQ.md" lang="en" dir="ltr">English</a>
</p>

---

# پرسش‌های متداول

<details>
<summary><strong>آیا قبولی در ممیزی یعنی سرور من امن است؟</strong></summary>

نه. CNAAX گزارش می‌دهد آیا کنترل‌های انتخاب‌شده قبول شدند، شکست خوردند، پشتیبانی نشدند یا قابل اعمال نبودند. امتیاز نشانگر کنترل‌های ارزیابی‌شده است، نه حکم امنیتی. نگاه کنید به [مدل ایمنی](Safety-Model.md).
</details>

<details>
<summary><strong>آیا <code>cnaax audit</code> چیزی را تغییر می‌دهد؟</strong></summary>

نه. detect و audit فقط‌خواندنی‌اند. تنها `apply` و `rollback` میزبان را تغییر می‌دهند و هر دو تراکنشی و پشتیبان‌دارند.
</details>

<details>
<summary><strong>آیا به root نیاز دارم؟</strong></summary>

ممیزی بدون دسترسی هم اجرا می‌شود اما با دقت کمتر. `apply` و `rollback` به root (یا توانایی نوشتن فایل‌های متأثر و پوشه وضعیت) نیاز دارند. برای تصویر کامل `sudo cnaax audit` اجرا کنید.
</details>

<details>
<summary><strong>تفاوت پروفایل و نقش چیست؟</strong></summary>

پروفایل انتخاب می‌کند **کدام قواعد** بررسی شوند. نقش تصمیم می‌گیرد **آیا یک قاعده** به این نوع سرور اعمال می‌شود. نگاه کنید به [پروفایل‌ها](Profiles.md) و [نقش‌های سرور](Server-Roles.md).
</details>

<details>
<summary><strong><code>apply --safe</code> چه چیزی را نگه می‌دارد؟</strong></summary>

تنها آیتم‌هایی با حداقل یک کنش، `change_risk: LOW`، ریسک قفل‌شدن `LOW` یا تنظیم‌نشده، بدون الزام تأیید و با بازگردانی در دسترس. در ۱.۲ این یعنی اصلاحات مجوز فایل برای `/etc/passwd`، `/etc/shadow` و `/etc/sudoers`، به‌همراه `SSH-003` و `SSH-004` در صورت شکست. نگاه کنید به [مدل ایمنی](Safety-Model.md).
</details>

<details>
<summary><strong>چرا SSH-001 وقتی SSH را تغییر نداده‌ام FAIL می‌شود؟</strong></summary>

بیشتر توزیع‌ها `PermitRootLogin` را به‌طور پیش‌فرض `prohibit-password` می‌گذارند. انتظار سخت‌گیرانه `no` است، پس میزبان تنظیم‌نشده ناموفق گزارش می‌شود. این همان هدف کنترل است.
</details>

<details>
<summary><strong>می‌توانم قاعده و پروفایل خودم را اضافه کنم؟</strong></summary>

بله. قواعد و پروفایل‌ها داده YAML هستند. فایل اضافه کنید، با `cnaax rules validate` و `cnaax profile validate` اعتبارسنجی کنید و پروفایل را انتخاب کنید. نگاه کنید به [قواعد و هندلرها](Rules-and-Handlers.md).
</details>

<details>
<summary><strong>آیا TUI تغییرات را اعمال می‌کند؟</strong></summary>

نه. داشبورد فقط‌خواندنی است. وقتی آماده بودید از `cnaax plan` و `cnaax apply` در خط فرمان استفاده کنید.
</details>

<details>
<summary><strong>CNAAX وضعیت و پشتیبان‌ها را کجا نگه می‌دارد؟</strong></summary>

`/var/lib/cnaax` برای root و `~/.local/state/cnaax` برای کاربر. پشتیبان‌ها زیر `transactions/<id>/backups/` هستند. وضعیت پس از حذف می‌ماند تا بازگردانی ممکن بماند؛ `uninstall-purge` پس از تأیید آن را حذف می‌کند.
</details>

<details>
<summary><strong>چگونه خروجی ماشین‌خوان بگیرم؟</strong></summary>

از `--json` با `detect`، `audit`، `plan`، `history`، `show`، `rules list` یا `profile list` استفاده کنید. JSON هرگز رنگی نیست. نگاه کنید به [مرجع خط فرمان](CLI-Reference.md).
</details>

<details>
<summary><strong>کدام توزیع‌ها پشتیبانی می‌شوند؟</strong></summary>

لینوکس مدرن مبتنی بر systemd، به‌ویژه Debian، Ubuntu، Fedora و توزیع‌های سازگار با RHEL. شرایط پشتیبانی‌نشده صریحاً گزارش می‌شوند.
</details>

<details>
<summary><strong>آیا CNAAX میزبان‌های راه دور را مدیریت می‌کند؟</strong></summary>

نه. فقط میزبان محلی را ممیزی و سخت‌سازی می‌کند.
</details>

<details>
<summary><strong>اگر یک اصلاح شکست بخورد چه می‌شود؟</strong></summary>

آیتم فوراً بازگردانی می‌شود، اجرا متوقف می‌شود (fail-closed) و تراکنش `FAILED` علامت می‌خورد. آیتم‌های قبلی تأیید شده‌اند. نگاه کنید به [تراکنش‌ها و بازگردانی](Transactions-and-Rollback.md).
</details>

<details>
<summary><strong>آیا بازگردانی هر چیزی را برمی‌گرداند؟</strong></summary>

بازگردانی پشتیبان‌های ثبت‌شده CNAAX برای یک تراکنش را بازمی‌گرداند و فایل‌های معمولی ساخته‌شده توسط آن تراکنش را حذف می‌کند. تغییرات بیرون از CNAAX را برنمی‌گرداند و هرگز پوشه‌ها را به‌صورت کامل لمس نمی‌کند.
</details>

<details>
<summary><strong>چرا امتیاز من بین اجراها تغییر می‌کند؟</strong></summary>

امتیاز کنترل‌ها و یافته‌های ارزیابی‌شده را بازتاب می‌دهد. `WARN` جریمه شدت را نصف می‌کند؛ `UNSUPPORTED`، `NOT_APPLICABLE`، `ERROR` و `SKIPPED` چیزی اضافه نمی‌کنند. دسترسی متفاوت یا نقش/پروفایل متفاوت می‌تواند کنترل‌های ارزیابی‌شده را تغییر دهد.
</details>

<details>
<summary><strong>چگونه کاملاً حذف کنم؟</strong></summary>

```sh
sudo make uninstall          # حفظ وضعیت برای بازگردانی
sudo make uninstall-purge    # حذف وضعیت نیز (تأیید لازم است)
```

نگاه کنید به [نصب و ساخت](Install-and-Build.md).
</details>

## جستارهای وابسته

- [واژه‌نامه](Glossary.md) — تعریف‌های دقیق
- [عیب‌یابی](Troubleshooting.md) — پیام‌های خطای مشخص
