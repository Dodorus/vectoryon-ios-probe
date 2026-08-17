# Vectoryon Mobile — Kandidat A (Capacitor, remote-first)

Bakeoff-Kandidat. Zeigt das bestehende Web-UI in einer nativen WebView,
**kein eigenes UI-Bundle** — gleiche Entscheidung wie `apps/desktop/` (Spec §6.1):
ein UI-Fix wirkt per Server-Deploy, ohne neu signiertes Store-Artefakt.

`www/` enthält nur eine Verbindungs-/Fehlerseite, keine Produktlogik.

## Eine App pro Umgebung

Die Origin steht **build-time** fest (Auflage S2, analog Desktop) — kein
Laufzeit-Schalter. `VX_ENV` entscheidet beim `cap sync`:

| | Staging *(default)* | Prod (`VX_ENV=prod`) |
|---|---|---|
| Origin | `https://app.lexj.ch` | `https://app.vectoryon.com` |
| Bundle-ID | `ch.vectoryon.mobile.staging` | `ch.vectoryon.mobile` |
| Name | Vectoryon Staging | Vectoryon |

Getrennte Bundle-IDs → beide parallel installierbar.

## Bauen

```bash
export JAVA_HOME=~/toolchain/jdk-21
export ANDROID_HOME=~/toolchain/android-sdk
export PATH=$JAVA_HOME/bin:$ANDROID_HOME/platform-tools:$PATH

npm install
npx cap add android
npm run android:build      # → android/app/build/outputs/apk/debug/app-debug.apk
```

iOS braucht macOS — läuft über `.github/workflows/mobile-release.yml`
(`runs-on: macos-15`), nicht lokal.

## Was die Shell macht — und was nicht

Nur WebView, Navigations-Allowlist und die Plugin-Brücke. Keine Produkt-/UI-Logik.

| Punkt | Umsetzung |
|---|---|
| Origin nicht konfigurierbar | `VX_ENV` zur Build-Zeit in `capacitor.config.ts`, kein Runtime-Schalter |
| Enge Navigation | `server.allowNavigation`: eigene Origin + `login.microsoftonline.com` + Supabase |
| Kein Cleartext | `cleartext: false`, `allowMixedContent: false` |

## Offene Messpunkte (Bakeoff)

- [ ] Läuft `server.url` mit aktivem Serwist-Service-Worker? (Capacitor injiziert
      bei SW-ausgelieferten Seiten teils nicht — Sieger-Killer laut Gutachten)
- [ ] Microsoft-OAuth-Redirect auf dem Gerät
- [ ] SSE-Agent-Turn über Minuten, App im Hintergrund
- [ ] DOCX-Download aufs Gerät
- [ ] Push/Kamera/Biometrie erreichbar von der Remote-Origin
