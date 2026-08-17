import type { CapacitorConfig } from '@capacitor/cli';

const PROD = process.env.VX_ENV === 'prod';

const ORIGIN = PROD ? 'https://app.vectoryon.com' : 'https://app.lexj.ch';
const HOSTNAME = PROD ? 'app.vectoryon.com' : 'app.lexj.ch';

const config: CapacitorConfig = {
  appId: PROD ? 'ch.vectoryon.mobile' : 'ch.vectoryon.mobile.staging',
  appName: PROD ? 'Vectoryon' : 'Vectoryon Staging',
  webDir: 'www',
  server: {
    url: ORIGIN,
    hostname: HOSTNAME,
    androidScheme: 'https',
    iosScheme: 'https',
    allowNavigation: [HOSTNAME, 'login.microsoftonline.com', '*.supabase.co'],
    cleartext: false,
  },
  android: {
    allowMixedContent: false,
  },
  ios: {
    limitsNavigationsToAppBoundDomains: false,
  },
  plugins: {
    PushNotifications: {
      presentationOptions: ['badge', 'sound', 'alert'],
    },
  },
};

export default config;
