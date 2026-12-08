<p align="center" dir="rtl">
  <a href="../index.html">
    <img src="../assets/cnaax-logo.png" alt="CNAAX — ممیزی و سخت‌سازی امنیت" width="420">
  </a>
</p>

<p align="center" dir="rtl">
  <strong>ویکی CNAAX</strong> ·
  <a href="../index.html">خانه</a> ·
  <a href="../Rule-Catalog.md" lang="en" dir="ltr">English</a>
</p>

---

# فهرست قواعد

۱۲ قاعده‌ای که با CNAAX 1.2 ارسال می‌شوند. شناسه‌ها پایدار هستند. مقادیر وضعیت، شدت و ریسک به‌صورت انگلیسی نوشته می‌شوند زیرا همان رشته‌های دقیق در خروجی ابزار هستند.

| شناسه | نام | دسته | شدت | ریسک تغییر | ریسک قفل‌شدن | اصلاح | پروفایل‌ها |
|-------|-----|------|-----|-------------|---------------|-------|-----------|
| CNAAX-USR-001 | تنها یک حساب UID صفر | users | CRITICAL | LOW | LOW | فقط ممیزی | all |
| CNAAX-SUDO-001 | محدودسازی مجوز sudoers | sudo | HIGH | LOW | LOW | بله | all |
| CNAAX-FS-001 | محدودسازی مجوز /etc/passwd | filesystem | MEDIUM | LOW | LOW | بله | all |
| CNAAX-FS-002 | محدودسازی مجوز /etc/shadow | filesystem | HIGH | LOW | LOW | بله | all |
| CNAAX-SVC-001 | نبود واحدهای systemd شکست‌خورده | services | MEDIUM | LOW | LOW | فقط ممیزی | all |
| CNAAX-LOG-001 | فعال بودن systemd journal | logging | MEDIUM | LOW | LOW | فقط ممیزی | all |
| CNAAX-SSH-001 | غیرفعال‌کردن ورود مستقیم root از SSH | ssh | HIGH | MEDIUM | MEDIUM | بله | standard+ |
| CNAAX-SSH-003 | ممنوعیت رمزهای خالی SSH | ssh | HIGH | LOW | LOW | بله | standard+ |
| CNAAX-SSH-004 | محدودسازی تلاش‌های احراز هویت SSH | ssh | MEDIUM | LOW | LOW | بله | standard+ |
| CNAAX-NET-001 | غیرفعال‌کردن ارسال IPv4 مگر در صورت نیاز | network | MEDIUM | MEDIUM | LOW | بله | standard+ |
| CNAAX-FW-001 | شناسایی بکند فعال فایروال | firewall | HIGH | LOW | LOW | فقط ممیزی | standard+ |
| CNAAX-SSH-002 | غیرفعال‌کردن احراز هویت با رمز SSH | ssh | HIGH | HIGH | HIGH | بله | strict+ |

«all» یعنی basic، standard، strict و high-security. «standard+» یعنی پروفایل‌های سرور (web، database، proxy، bastion، container-host) که از standard ارث می‌برند نیز. برای حل دقیق نگاه کنید به [پروفایل‌ها](Profiles.md).

## خلاصه

- **قابل اصلاح (۸):** SUDO-001، FS-001، FS-002، SSH-001، SSH-002، SSH-003، SSH-004، NET-001.
- **فقط ممیزی (۴):** USR-001، SVC-001، LOG-001، FW-001. قواعد فقط‌ممیزی به‌عمد هیچ کنش خودکاری ندارند.
- **بیشترین ریسک عملیاتی:** SSH-002 (ریسک تغییر HIGH، ریسک قفل‌شدن HIGH)، سپس SSH-001 (MEDIUM/MEDIUM) و NET-001 (MEDIUM/LOW).
- **همیشه بخشی از `basic`:** شش کنترل پایه (USR، SUDO، FS-001، FS-002، SVC، LOG).

## جزئیات

- **CNAAX-FS-001** — `/etc/passwd`، محدودکننده `mode<=0644`، مالک `root:root`.
- **CNAAX-FS-002** — `/etc/shadow`، محدودکننده `mode<=0640`، مالک `root`. سیستمی با مجوز سخت‌گیرانه‌تر (مانند `0000`) قبول می‌شود و هرگز باز نمی‌شود.
- **CNAAX-SUDO-001** — `/etc/sudoers`، محدودکننده `mode<=0440`، مالک `root:root`.
- **CNAAX-SSH-001** — `PermitRootLogin no`؛ نیازمند `openssh-server`؛ نقش‌های مجاز: generic-server، web-server، database-server، reverse-proxy، bastion؛ نیازمند تأیید.
- **CNAAX-SSH-002** — `PasswordAuthentication no`؛ نیازمند `openssh-server`؛ ریسک تغییر HIGH، ریسک قفل‌شدن HIGH؛ فقط پروفایل‌های strict؛ نیازمند تأیید.
- **CNAAX-SSH-003** — `PermitEmptyPasswords no`؛ نیازمند `openssh-server`.
- **CNAAX-SSH-004** — `MaxAuthTries <= 4` (مقایسه عددی `lte`)؛ نیازمند `openssh-server`.
- **CNAAX-NET-001** — `net.ipv4.ip_forward = 0`؛ نقش‌های مستثنی: container-host، vpn-server، reverse-proxy؛ ریسک تغییر MEDIUM با تأیید اجباری (وابسته به میزبان).
- **CNAAX-FW-001** — بکند فعال فایروال (شناسایی firewalld/nftables/iptables)؛ فقط ممیزی.
- **CNAAX-LOG-001** — فعال بودن `systemd-journald`؛ نیازمند systemd.
- **CNAAX-SVC-001** — نبود واحدهای systemd شکست‌خورده؛ نیازمند systemd.
- **CNAAX-USR-001** — دقیقاً یک حساب UID صفر (`root`)؛ به‌عمد فقط ممیزی: CNAAX هرگز کاربر حذف نمی‌کند.

## خواندن ستون‌ها

| ستون | معنا |
|------|------|
| شدت | تأثیر یافته بر امتیاز ممیزی و گزارش. |
| ریسک تغییر | میزان اختلالی که اصلاح می‌تواند ایجاد کند. |
| ریسک قفل‌شدن | احتمال از دست رفتن دسترسی مدیریتی خودتان. |
| اصلاح | «بله» یعنی کنش تأییدشده و قابل بازگردانی وجود دارد. |
| پروفایل‌ها | پروفایل‌های همراهی که قاعده را به‌طور پیش‌فرض انتخاب می‌کنند. |

> «فقط ممیزی» بودن یک قاعده تصمیم طراحی آگاهانه است، نه ویژگی گمشده. CNAAX ترجیح می‌دهد مشکل واقعی را گزارش کند تا اصلاح غیرقابل‌تأیید یا مخرب انجام دهد.

## جستارهای وابسته

- [قواعد و هندلرها](Rules-and-Handlers.md) — ساختار و رفتار هندلرها
- [پروفایل‌ها](Profiles.md) — مجموعه‌های مؤثر قواعد
- [نقش‌های سرور](Server-Roles.md) — دلیل استثنای برخی قواعد بر اساس نقش
