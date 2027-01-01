# Aufgaben: Sunset Client Features

Diese Liste ist die Arbeitsliste für den Ausbau des Clients. Jeder Punkt wird erst
abgehakt, wenn er im Spiel gebaut, geprüft und auf `starling` gepusht ist.

Legende:

- `[ ]` offen
- `[~]` angefangen, noch nicht fertig
- `[x]` fertig und geprüft

Regeln (siehe [AGENTS.md](AGENTS.md)):

- Alles ist standardmäßig **aus**. Ein frischer Start verhält sich wie Vanilla.
- Jeder sichtbare Text nutzt einen Übersetzungsschlüssel, keine festen englischen Texte.
- Nur Features, die auf Mehrspieler-Servern erlaubt sind, dürfen Standard sein.
  Freelook, Fullbright, Entity Culling im Kampf und ähnliche Helfer sind auf vielen
  Servern verboten. Sie bleiben aus und bekommen einen Hinweis in der Oberfläche.
- Funktionen, die Daten an Dritte schicken (Chat-Übersetzer, Discord RPC, Cloud Sync),
  brauchen eine klare Zustimmung des Spielers.

Schon in Sunset vorhanden und hier nur als Hinweis genannt (nicht neu bauen):
FPS-Counter, Keystrokes und Zoom gibt es als offizielle native Mods
(`docs/extras.md`), Auto-Reconnect, Chat-Zeitstempel, Chat-Kopie, Chat-Suche und
kompakter Chat sind Extras. Diese Punkte unten sind trotzdem aufgeführt, weil sie
in die neue Client-Oberfläche gehören.

## 1. HUD & Interface

- [ ] FPS-Counter (vorhanden als native Mod; in die Client-HUD einbinden)
- [ ] CPS-Counter (Links/Rechts)
- [ ] Keystrokes (vorhanden als native Mod; in die Client-HUD einbinden)
- [ ] Ping-Anzeige
- [ ] Koordinaten (XYZ)
- [ ] Biome-Anzeige
- [ ] Uhrzeit im Spiel
- [ ] Armor Status
- [ ] Durability HUD
- [ ] Potion Effects HUD
- [ ] Target HUD
- [ ] Inventory HUD
- [ ] Bossbar HUD
- [ ] Compass HUD
- [ ] Direction HUD
- [ ] Custom Crosshair
- [ ] Mini-Map
- [ ] Session Info

## 2. Performance

- [ ] FPS Booster
- [ ] Entity Culling
- [ ] Better Chunk Loading
- [ ] Dynamic FPS
- [ ] Memory Optimizer
- [ ] Fast World Loading
- [ ] Animation Optimizer
- [ ] Low-Particles-Modus
- [ ] Custom FPS Limiter

## 3. Customization

- [ ] GUI Editor
- [ ] HUD Editor
- [ ] Custom Themes
- [ ] RGB-Text
- [ ] Farbverläufe (Gradients)
- [ ] Custom Fonts
- [ ] Blur Effect
- [ ] Rounded Corners
- [ ] Animierte Menüs
- [ ] Custom Main Menu
- [ ] Hintergrundbilder
- [ ] ClickGUI
- [ ] Mod-Profile
- [ ] Config speichern und laden

## 4. PvP Features

- [ ] Hit Color
- [ ] Damage Tint
- [ ] Combo Counter
- [ ] Hit Sound
- [ ] Kill Counter
- [ ] Keystrokes (siehe Abschnitt 1)
- [ ] CPS Display (siehe Abschnitt 1)
- [ ] Reach Display (nur Anzeige)
- [ ] Crosshair Customizer
- [ ] Potion Timer
- [ ] Arrow Counter
- [ ] Totem Counter
- [ ] Cooldown Display
- [ ] Scoreboard HUD

## 5. World & Visuals

- [ ] Fullbright (nur mit Hinweis auf Server-Regeln)
- [ ] Custom Sky
- [ ] Custom Fog
- [ ] Time Changer (Client-side)
- [ ] Clear Water
- [ ] Better Animations
- [ ] Custom Particles
- [ ] Block Overlay
- [ ] Damage Indicator
- [ ] Item Physics
- [ ] Zoom (vorhanden als native Mod; in die Client-Oberfläche einbinden)
- [ ] Freelook (wo erlaubt, Standard aus)
- [ ] Screenshot Mode

## 6. Quality of Life

- [ ] Auto GG
- [ ] Auto Reconnect (vorhanden als Extra; in die Client-Oberfläche einbinden)
- [ ] Chat Timestamps (vorhanden als Extra)
- [ ] Chat Translator (Daten gehen an Dritten; nur mit Zustimmung)
- [ ] Better Chat
- [ ] Inventory Search
- [ ] Item Counter
- [ ] Recipe Book Improvements
- [ ] Waypoints
- [ ] Death Coordinates
- [ ] Chat Copy (vorhanden als Extra)
- [ ] Middle Click Friends
- [ ] Quick Settings

## 7. Sound & Animation

- [ ] Custom Hit Sounds
- [ ] Menu Music
- [ ] UI Sounds
- [ ] Smooth GUI Animations
- [ ] Custom Walking Animation
- [ ] Custom Eating Animation
- [ ] Custom Equip Animation
- [ ] Animated Notifications

## 8. Extra Features

- [ ] Mod Toggle Notifications
- [ ] Friend System (braucht Server-Backend, z. B. Sunset Cloud)
- [ ] Discord RPC (Daten gehen an Discord; nur mit Zustimmung)
- [ ] Custom Cape (lokal)
- [ ] Client Updater
- [ ] Account Profiles
- [ ] Language Selector
- [ ] Config Cloud Sync (braucht Sunset-Cloud-Endpunkt und Konto)
- [ ] Update Checker
- [ ] Custom Loading Screen
- [ ] Easter Eggs

## 9. Besonders coole Client-Features

- [ ] Mod-Menü mit Suchfunktion
- [ ] Ingame-HUD-Editor mit Drag & Drop
- [ ] RGB- und Gradient-Editor
- [ ] Eigene ClickGUI mit Animationen
- [ ] Theme Marketplace (braucht Backend und Moderation)
- [ ] Mod-Presets (PvP, Survival, Bedwars)
- [ ] Benachrichtigungs-System
- [ ] Animierte Module-Buttons
- [ ] Custom Main Menu mit Partikeln
- [ ] Ingame-Config-Editor

## 10. Empfohlene Must-have-Features

- [ ] Modernes ClickGUI
- [ ] Animiertes Mod-Menü
- [ ] HUD-Editor mit Drag & Drop
- [ ] RGB- und Gradient-Editor
- [ ] Custom Fonts
- [ ] Smooth GUI Animationen
- [ ] Verschiedene Client-Themes
- [ ] Mod-Presets (PvP, Survival, Bedwars)
- [ ] Custom Main Menu
- [ ] Hintergrund mit Partikeleffekten
- [ ] Notification-System
- [ ] Animierte Module-Buttons
- [ ] Ingame-Config-Editor
- [ ] Config speichern und laden
- [ ] Theme Marketplace
- [ ] Mod-Suchfunktion
- [ ] HUD-Elemente frei verschieben
- [ ] HUD-Elemente skalieren
- [ ] HUD-Elemente ein- und ausblenden
- [ ] Live-Vorschau für Änderungen
- [ ] Eigene Farbschemas
- [ ] Client-Profil-System
- [ ] Sound-Effekte für GUI-Aktionen
- [ ] Custom Loading Screen
- [ ] Easter Eggs
- [ ] Screenshot Manager

## Stand

Die Liste ist angelegt. Die Features selbst sind noch nicht gebaut.

Vorschlag für die Reihenfolge:

1. Grundlage: Modul-Registry, Config-Datei (`sunset-client.txt`), Themes, Presets,
   Benachrichtigungen, Suchfunktion in einer neuen Client-Seite der Optionen.
2. HUD-Elemente mit Editor (Position, Größe, Sichtbarkeit, Live-Vorschau).
3. Visuelle und QoL-Features, die nur den Client betreffen.
4. Alles, was Server, Backend oder Dritte braucht (Freunde, Cloud Sync,
   Theme Marketplace, Discord RPC, Übersetzer) zuletzt, mit Datenschutz-Hinweis.
