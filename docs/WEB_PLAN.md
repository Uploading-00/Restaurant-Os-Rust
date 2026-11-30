# Plan: الواجهة الموازية الكاملة — V1 (معدّل)

**Spec:** `rust/docs/WEB_SPEC.md` (معتمد). **Tasks:** `rust/docs/WEB_TODO.md`.

## التعديل المطبق

بناءً على طلب تعديل الخطة: التنفيذ **رأسي ومُبوّب ببوابات خضراء**، Electron مؤجل إلى النهاية، والمهام الكبيرة مقسّمة.

## Approach

- تنفيذ رأسي: كل شريحة تُسلّم API Rust + اختبار تكامل + hook/شاشة web + اختبار Vitest.
- لا إعادة كتابة لـ M1؛ `/api/v1` scope مضاف مع إبقاء المسارات القديمة.
- بوابة مرحلة: لا نبدأ مرحلة قبل أن تكون السابقة خضراء (`cargo test --workspace` + clippy + fmt + web test/build).
- Desktop خارج المسار الحرج؛ يُنفّذ في P7.

## Phases

| Phase | الهدف | بوابة الخروج |
|---|---|---|
| P0 | أساس الواجهة + `/api/v1` | health عبر v1، web build/test خضراء |
| P1 | هوية + RBAC + setup/login/users | auth/users/rbac خضراء، setup/login تعمل |
| P2 | كتالوج كامل + menu/upload | catalog/menu/upload خضراء، شاشات catalog تعمل |
| P3 | الطلبات والدفع + POS/waiter | orders خضراء، POS flow يعمل |
| P4 | KDS/board + SSE | kds خضراء، KDS/board تتحدث عبر SSE |
| P5 | إعدادات + ورديات + طباعة tcp/dummy | settings/shifts خضراء، shift dialog يعمل |
| P6 | الصالة + تقارير + audit + export | floor/reports خضراء، شاشات admin كاملة |
| P7 | Electron + E2E كامل + smoke-full | `rust/desktop` يعمل، smoke-full أخضر، VERIFICATION مكتمل |

## Risks & Mitigations

| الخطر | التخفيف |
|---|---|
| تضخّم النطاق | بوابة خضراء لكل مرحلة؛ لا تقدم قبل اكتمال السابقة |
| انحراف عقد M1 | اختبارات M1 تبقى ضمن `cargo test --workspace` |
| SSE بدل Socket.IO | تنبيه فقط + إعادة قراءة REST؛ اختبار reconnect |
| إعادة استخدام `@ros/ui/shared` | قراءة فقط عبر alias؛ لا تعديل للحزم |
| طباعة USB / cloud | خارج النطاق صراحةً |
| Electron | مؤجل إلى P7، منفصل عن `apps/desktop` |

## Verification Checkpoints

- بعد كل مهمة Rust: اختبار الشريحة أخضر.
- بعد كل مرحلة: `cargo test --workspace` + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo fmt --all -- --check`.
- بعد كل شريحة web: `npm --prefix rust/web test`؛ وعند الحاجة `npm --prefix rust/web run build`.
- P7: `npm --prefix rust/web run e2e` + `./rust/scripts/smoke-full.sh`.

## Parallelism

- داخل المرحلة: Rust repo/test أولاً، ثم API، ثم web feature/screen.
- لا توازٍ بين المراحل. التوازٍ فقط لمهام غير متداخلة داخل نفس المرحلة.