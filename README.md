# DiCo Manager

Desktop-App zum Erstellen und Verwalten von **Konformitätserklärungen nach D.M. 37/2008**
(Dichiarazione di conformità) für Elektro, Sanitär, Heizung/Klima, Gas u. a. – zweisprachig DE/IT.

## Funktionen
- Firmendaten mit Logo, Stempel, Unterschriften, Handelskammer-/Handwerksalbum-Nr., Befähigungen (Art. 1 a–g)
- Kunden & Objekte (Anlagenstandorte, Eigentümer, Nutzung, Katasterdaten)
- Erklärung nach Modell Anlage I (DE, IT oder zweisprachig), fortlaufende Nummer pro Jahr
- Pflichtanlagen-Checkliste mit automatischer Erkennung
- Materialliste (Relazione materiali) mit Vorlagen je Gewerk
- Messprotokolle: Elektro (CEI 64-8/6, Sichtprüfung, Riso, FI, Zs, TT-Bedingung mit Auto-Bewertung),
  Druck-/Dichtheitsprüfung, Verbrennungsanalyse
- Schaltschema = Stromlaufplan-Editor (derselbe Programmteil wie die Stromlaufplan-App, Datei `dist/slp.html`): Assistent, Bemessung nach CEI 64-8, Einlinienschema, allpoliger Detailplan, Steuerstromblätter, Zeichenmodus; Kunde und Anlage kommen aus der Erklärung, Blätter werden mitgedruckt (A4 quer), Stromkreise per Klick ins Messprotokoll; alte Schaltschemata lassen sich umwandeln
- Anhänge (PDF, Bilder …) – Bilder werden mitgedruckt
- Suche, Filter nach Gewerk/Jahr/Status, Abschließen (friert Daten ein), Duplizieren
- PDF/Druck über den Windows-Druckdialog („Microsoft Print to PDF“)
- Datensicherung als eine JSON-Datei (inkl. Anhänge) + Wiederherstellung

Die Daten liegen lokal auf dem PC (WebView2-Speicher der App). **Regelmäßig „Datensicherung“ nutzen!**

## Schnell testen ohne Build
`dist/index.html` einfach im Browser (Edge/Chrome) öffnen – die App läuft komplett ohne Internet.
(Achtung: Daten im Browser und in der EXE sind getrennt. Übertragen per Sicherung/Wiederherstellung.)

## EXE über GitHub bauen (ohne eigene Entwicklungsumgebung)
1. Auf github.com ein neues (privates) Repository anlegen, z. B. `dico-manager`.
2. Den gesamten Inhalt dieses Ordners hochladen („Add file → Upload files“) – **inklusive** des
   versteckten Ordners `.github` (ggf. mit GitHub Desktop oder `git push`).
3. Unter **Actions** startet „Windows-EXE bauen“ automatisch (oder manuell: „Run workflow“). Dauer ca. 10–15 Min.
4. Nach Abschluss im Lauf unten bei **Artifacts** „DiCo-Manager-Windows“ herunterladen. Darin:
   - `DiCo Manager_1.0.0_x64-setup.exe` – Installer (empfohlen)
   - `DiCo Manager_1.0.0_x64_de-DE.msi` – MSI-Installer
   - `dico-manager.exe` – direkt startbar (benötigt WebView2, ist in Windows 10/11 vorhanden)
5. Optional: Tag `v1.0.0` pushen → es wird automatisch ein GitHub-Release mit den Installern erstellt.

Windows SmartScreen warnt bei unsignierten Programmen → „Weitere Informationen → Trotzdem ausführen“.

## Lokal bauen (optional)
Voraussetzungen: Node.js 20+, Rust (rustup), Visual Studio Build Tools (C++).
```
npm install
npx tauri dev     # Entwicklung
npx tauri build   # Installer erzeugen
```

## Struktur
```
dist/index.html            die komplette App (HTML/CSS/JS, keine externen Abhängigkeiten)
src-tauri/                 Tauri-2-Hülle (Rust) + Icons
.github/workflows/         GitHub Action für den Windows-Build
```

## Hinweis
Die Formulartexte orientieren sich am Modell Anlage I des D.M. 37/2008. Bitte vor dem produktiven
Einsatz mit dem aktuell gültigen Vordruck bzw. den Vorgaben der Handelskammer/des Landes abgleichen.
Die automatischen Grenzwertprüfungen sind eine Hilfe und ersetzen nicht die fachliche Bewertung.


## Stromlaufplan-Editor aktualisieren
`dist/slp.html` ist eine Kopie von `src/index.html` aus dem Repository `stromlaufplan`. Nach Änderungen an der Stromlaufplan-App die Datei hierher kopieren und hochladen.
