# iOS Build Probe

Zwei Wrapper-Shells, die dieselbe Frage beantworten sollen: **baut das für iOS durch?**

Beide laden eine öffentliche URL in eine WebView. Das ist der ganze Inhalt —
kein Anwendungscode, keine Secrets, keine Geschäftslogik. Das Repo ist
öffentlich, weil macOS-Runner für öffentliche Repos kostenlos sind und iOS sich
nirgends ausser auf macOS bauen lässt.

| Ordner | Kandidat |
|---|---|
| `tauri/` | Tauri Mobile v2 |
| `capacitor/` | Capacitor 7 |

Der Workflow `.github/workflows/ios-probe.yml` baut beide unsigniert. Es geht um
„kompiliert es", nicht um ein installierbares Artefakt.
