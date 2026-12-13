<p align="center">
  <img src="docs/images/icon.png" width="112" height="112" alt="FM27 Trainer-icoon">
</p>

<h1 align="center">FM27 Trainer</h1>

<p align="center">
  <strong>Lees je Tactical Effectiveness uit, laat de app je zwakste gebieden trainen<br>
  en beheer je club live, voor Football Manager 27.</strong>
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="#functies">Functies</a> ·
  <a href="#installeren">Installeren</a> ·
  <a href="#hoe-het-werkt">Hoe het werkt</a> ·
  <a href="docs/TECHNICAL.md">Technische notities</a>
</p>

<p align="center">
  <img src="docs/images/overview.png" alt="FM27 Trainer 0.2.9 · Tactical Effectiveness" width="95%">
</p>
<h2 align="center"><a href="https://ko-fi.com/semhiel">♥  Steun FM27 Trainer op Ko-fi</a></h2>

---

FM27 introduceerde **Tactical Effectiveness**: vier onderdelen (Tactical Understanding, Player Ability, Player
Buy-In, Next Match Info) en 17 key factors. Bij Tactical Complexity is een lagere waarde gunstiger. FM27 Trainer
leest die waarden uit je spel, maakt een trainingsplan dat op je zwakste gebieden mikt, en zet het rechtstreeks
in FM's trainingskalender, week na week.

## Functies

- **Tactical Effectiveness uitlezen.** Open de *Breakdown* in FM en klik *Lees FM-scherm*. De app legt het
  venster vast, leest de labels met OCR op je eigen computer en meet alle 17 taartmeters en 4 balken uit.
- **Training automatisch in FM.** *Zet training in FM* plant elke komende week rond je echte wedstrijden en
  schrijft de sessies in FM's eigen kalender. Het ritme komt uit de presets van Sports Interactive (herstel na
  een wedstrijd, Match Preparation de dag ervoor, conditie in de voorbereiding); de tactische sessies gaan naar je
  zwakste gebieden. Wedstrijd- en reisdagen blijven van FM, en niets op of vóór vandaag wordt aangepast. FM's
  assistent plant elke week de komende 1–2 weken opnieuw in (en zodra wedstrijden veranderen); met *Training
  automatisch bijhouden* controleert de app de datum elke acht seconden en het plan elke twee minuten bij een gelijkblijvende datum. Het logboek laat zien
  wat FM wilde en wat er is teruggezet.
- **Club en selectie.** Transfer- en loonbudget instellen, blessures genezen, schorsingen opheffen, moraal naar de
  top. Alles is ongedaan te maken en blijft pas bewaard als je in FM opslaat.
- **Transfers.** Verkoop een speler direct aan elke club, of koop er een: kies een club, kies een speler uit het
  eerste elftal, bepaal som en salaris, controleer, en hij staat in je selectie; het geld gaat meteen tussen de
  clubs over. Alles is ongedaan te maken tot je in FM opslaat.
- **Spelregels.** De Club-pagina heeft de twee schakelaars die de in-game editor van FM voor je manager kent:
  spelers altijd registreren en rugnummers altijd aanpassen.
- **Tactisch begrip.** De selectiepagina laat per onderdeel zien hoe goed de selectie je huidige tactiek kent, en
  zet het met één klik op het maximum, zoals de in-game editor van FM: het begrip van elke speler voor elke
  instelling naar 100 %. FM laat het elke speelweek weer zakken; met een schakelaar houdt de app het op 100 %
  zolang hij open staat. Spelers die nog nooit met het team trainden, doen pas mee als ze dat hebben gedaan.
- **Tactiek.** De pagina Tactiek leest je tactiek uit FM (rollen met en zonder bal, posities, attributen) en toont
  per plek hoe goed de speler past, wie in de selectie beter past, de beste elf en rollen die beter bij een speler
  passen. De scores zijn een eigen inschatting van de app; er verandert niets in FM. Live nagekeken op de Mac, op
  Windows tot nu toe alleen in simulatie.
- **Planning en export.** Week- en seizoensplan als HTML (printbaar), CSV en JSON, ook zonder module.
- **Eigen trainingsschema’s.** Sleep een FM27-schema naar de app of kies **Training → Importeer .fmf**. Wijs één of meer weken toe of laat een reeks schema’s herhalen. [Uitleg](docs/GUIDE.md#import-a-club-training-schedule).

- **Nederlands, Engels en [Portugees](README.pt.md).** Volgt de taal van je systeem; wisselen kan altijd in de zijbalk.

## Installeren

Stap voor stap, met wat je doet als de app niet verbindt: **[Aan de slag (Engels)](docs/GUIDE.md)**.

| Platform | Download | Starten |
|---|---|---|
| Windows 10/11 | [Windows-zip](https://github.com/SemHiel2003/fm27-trainer/releases/latest/download/FM27-Trainer-Windows.zip) | Pak de zip uit. Kies **Start via Steam** of **Xbox / Game Pass** voor de lokaal geïnstalleerde pc-versie. |
| macOS 13+ | [Universele DMG](https://github.com/SemHiel2003/fm27-trainer/releases/latest/download/FM27-Trainer-macOS.dmg) | Sleep naar Apps, open Steam, sluit FM en kies **Start FM met module** in de trainer. |
| Linux | [Steam Proton-pakket](https://github.com/SemHiel2003/fm27-trainer/releases/latest/download/FM27-Trainer-Linux-Proton.tar.gz) | Volg de [Linux-handleiding](docs/LINUX.md) voor de Steam-startoptie en schermherkenning. |

**Versie 0.2.10** herkent FM 27.2.0 op Steam (27154886) en PC Game Pass (0.9.2667.0).
Deze builds beginnen in de leesmodus. Controleer eerst je team, datum en selectie en maak een back-up.
Via *Instellingen → Live in FM* kun je wijzigingen toestaan voor de huidige verbinding. Live-gebruik op
deze builds moet nog in echte saves worden getest. Xbox-console en Cloud Gaming worden niet ondersteund.

Bij een onvolledige meting controleer en bevestig je eerst de waarden. De planner kan baltraining
afwisselen en extra individuele ontwikkeling inplannen. Voor bondscoaches zijn alleen geschikte
trainingen beschikbaar. Zie ook de [handleiding](docs/GUIDE.md).

## Hoe het werkt

| Onderdeel | Wat het doet |
|---|---|
| Scherm uitlezen | Legt het FM-venster vast, vindt de 17 labels met OCR en meet elke taartmeter: FM vult die met de klok mee vanaf 12 uur en kleurt van rood naar groen. |
| Planner | Gebruikt de 59 sessies en 99 presets uit FM27's eigen game-data (namen, limieten per week, effecten), houdt het ritme van SI rond wedstrijden aan en verdeelt de tactische sessies naar tekort. |
| Live-module | Op macOS een kleine bibliotheek die met FM meestart (zoals [FMSuperScout](https://github.com/mavarobli/FMSuperScout)); op Windows leest de app `fm.exe` rechtstreeks. Hij vindt de objecten van de game via hun C++-klassenamen en de tabellen van de game, en leest of schrijft alleen op verzoek, na controle. |

## Veiligheid

- **Alleen single-player.**
- **Leesmodus op nieuwe builds.** Op een niet-geteste build (na een FM-patch, tot de nieuwe indeling is gecontroleerd)
  staat de app op alleen lezen, tot je aanpassen zelf toestaat in Instellingen.
- **Ongedaan maken** voor elke wijziging en **Backup saves** met één klik.
- Geen account of telemetrie. Alleen **Online bijwerken** vraagt wisselkoersen op bij frankfurter.dev of open.er-api.com. Spelgegevens blijven lokaal.

## Zelf bouwen

```bash
./bundle.sh     # ontwikkelversie voor deze Mac
./release.sh    # universele app, ondertekend met Developer ID, genotariseerd, in een .dmg
```

## Disclaimer

FM27 Trainer is een onafhankelijk fanproject en niet verbonden aan Sports Interactive of SEGA. Football Manager
is een handelsmerk van Sports Interactive / SEGA. Gebruik op eigen risico en bewaar backups van je saves.

## Licentie

[MIT](LICENSE) © 2026 Sem Hiel
