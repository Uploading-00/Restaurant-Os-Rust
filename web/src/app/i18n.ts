import i18next from 'i18next';
import { initReactI18next } from 'react-i18next';

const resources = {
  ar: {
    translation: {
      appName: 'نظام المطعم',
      common: {
        langAr: 'العربية',
        langFr: 'Français',
        working: 'جارٍ التنفيذ…',
      },
      setup: {
        title: 'إعداد المطعم',
        subtitle: 'أنشئ مطعمك والمستخدم الأول (مالك) للمتابعة',
        restaurantName: 'اسم المطعم',
        branchName: 'اسم الفرع',
        ownerName: 'اسم المالك',
        pin: 'رمز الدخول (PIN)',
        email: 'البريد الإلكتروني (اختياري)',
        password: 'كلمة المرور (اختيارية)',
        submit: 'إنشاء الحساب',
      },
      login: {
        title: 'تسجيل الدخول',
        subtitle: 'أدخل رمز الدخول للمتابعة',
        pin: 'رمز الدخول (PIN)',
        email: 'البريد الإلكتروني',
        password: 'كلمة المرور',
        submit: 'الدخول',
        switchToPassword: 'الدخول بالبريد وكلمة المرور',
        switchToPin: 'الدخول برمز PIN',
      },
      errors: {
        generic: 'حدث خطأ، حاول مرة أخرى',
        invalidPin: 'رمز الدخول يجب أن يكون من 4 إلى 8 أرقام',
        invalidForm: 'تحقق من الحقول المطلوبة',
      },
    },
  },
  fr: {
    translation: {
      appName: 'Restaurant OS',
      common: {
        langAr: 'العربية',
        langFr: 'Français',
        working: 'Traitement…',
      },
      setup: {
        title: 'Configuration du restaurant',
        subtitle: 'Créez votre restaurant et le premier utilisateur (propriétaire)',
        restaurantName: 'Nom du restaurant',
        branchName: 'Nom de la succursale',
        ownerName: 'Nom du propriétaire',
        pin: 'Code PIN',
        email: 'E-mail (optionnel)',
        password: 'Mot de passe (optionnel)',
        submit: 'Créer le compte',
      },
      login: {
        title: 'Connexion',
        subtitle: 'Entrez votre code PIN pour continuer',
        pin: 'Code PIN',
        email: 'E-mail',
        password: 'Mot de passe',
        submit: 'Se connecter',
        switchToPassword: 'Connexion par e-mail et mot de passe',
        switchToPin: 'Connexion par code PIN',
      },
      errors: {
        generic: "Une erreur s'est produite, réessayez",
        invalidPin: 'Le code PIN doit contenir de 4 à 8 chiffres',
        invalidForm: 'Vérifiez les champs requis',
      },
    },
  },
} as const;

if (!i18next.isInitialized) {
  void i18next.use(initReactI18next).init({
    resources,
    lng: 'ar',
    fallbackLng: 'ar',
    interpolation: { escapeValue: false },
    returnNull: false,
  });
}

export function applyHtmlDirection(language: string): void {
  const lang = language.startsWith('ar') ? 'ar' : 'fr';
  document.documentElement.lang = lang;
  document.documentElement.dir = lang === 'ar' ? 'rtl' : 'ltr';
}

export const i18n = i18next;
