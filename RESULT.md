Cloud run board-10b-r7-ui-30dec: DONE

Verified 703224940eb9c3904ca2079eb56ca8ea1b7d4929 (contains upstream develop 3fa5d4cfb: merge-base check passed; upstream develop was 3fa5d4cfb at run time). Nothing on the branch fixed or changed.

## Setup (worked)
- apt-get update + install webkit2gtk-4.1/gtk3/rsvg/appindicator: exit 0
- Rust 1.95.0 (auto-installed per rust-toolchain.toml); Node v22.24.0; 4 cores
- npm ci: exit 0; `npm exec --no -- biome --version`: 2.5.5
- npm run fixture:pages: exit 0, 187 s, `wrote src/dev/pageHarness/fixture.generated.ts (676 KB)`
- Browser: preinstalled Playwright Chromium /opt/pw-browsers/chromium-1243 (159.0.8154.112), global playwright 1.63.0

## A. Gates

| Command | Exit | Seconds | Result |
|---|---|---|---|
| npm run format:check | 0 | 1 | Checked 1278 files. No fixes applied. |
| npm run lint | 0 | 1 | Checked 1280 files. No fixes applied. |
| npm run knip | 0 | 2 | no findings |
| npm run build | 0 | 21 | tsc + vite build OK |
| vitest run src/i18n | 0 | 10 | 14 files passed (14), 101 tests passed (101) |
| vitest run home, dashboard, manager, Dashboard.test.tsx, pageHarness, designSystem | 0 | 36 | 51 files passed (51), 556 tests passed (556) |
| npm test | 0 | 289 | 542 files passed (542), 6014 tests passed (6014), 287.93 s |

No failures, so no file needed a separate rerun.

## B. Deliberate faults

Each old text matched once (F10: the one `whyMargin` line in de.json). F9 moved the line to just after the spread's closing `),`. Each file was restored with git checkout; `git status --porcelain` was empty after each. No suite-level or parse errors.

| # | Count | Verdict | Tests failed / run | Failing tests |
|---|---|---|---|---|
| F1 | 1 | CAUGHT | 1 / 99 | HomeBoardCard.test.tsx: HomeBoardCard gives no verdict before the season starts |
| F2 | 1 | CAUGHT | 2 / 99 | HomeBoardCard.test.tsx: HomeBoardCard opens the board's reasons by a button that says it is expanded<br>HomeBoardCard.test.tsx: HomeBoardCard leaves out the reasons worth nothing, as in a first season |
| F3 | 1 | CAUGHT | 1 / 99 | HomeBoardCard.test.tsx: HomeBoardCard shows the target alone until the standing answers |
| F4 | 1 | CAUGHT | 1 / 99 | HomeBoardCard.test.tsx: HomeBoardCard says what the board blames while a warning stands |
| F5 | 1 | CAUGHT | 1 / 99 | HomeBoardCard.test.tsx: HomeBoardCard draws a mandate's target once, with its wins as a milestone and not a demand |
| F6 | 1 | CAUGHT | 1 / 99 | HomeBoardCard.test.tsx: HomeBoardCard ends the reasons on the margin that leads from the request to the target |
| F7 | 1 | CAUGHT | 1 / 192 | DashboardAlerts.test.tsx: DashboardAlerts brings the section an alert is about into view and focus |
| F8 | 1 | CAUGHT | 1 / 192 | boardWarningAlert.test.ts: boardWarningAlert says final warning and names both causes |
| F9 | 1 | CAUGHT | 1 / 65 | Dashboard.test.tsx: Dashboard leads the alerts with the board's warning from the backend's standing |
| F10 | 1 | CAUGHT | 2 / 101 | localeCoverage.test.ts: locale coverage keeps every supported locale aligned with English translation keys<br>placeholderParity.test.ts: locale interpolation placeholders matches every locale's placeholder set to English |

## C. Screenshots

58 PNGs in shots/. Shots with a non-empty `unanswered`, non-empty `pastEdge()` or a console error: 0 . Both probes were read after any Why opening. `dark` class matched the theme; every card fits inside its scroller's height; olderSave has 0 buttons, all others 1.

| Shot (shots/NAME.png) | unanswered / pastEdge / errors | Why aria-expanded | card WxH |
|---|---|---|---|
| fixture-light-1280x800 | 0 / 0 / 0 | true | 976x438 |
| fixture-light-960x640 | 0 / 0 / 0 | true | 656x438 |
| fixture-dark-1280x800 | 0 / 0 / 0 | true | 976x438 |
| fixture-dark-960x640 | 0 / 0 / 0 | true | 656x438 |
| onCourse-light-1280x800 | 0 / 0 / 0 | false | 976x338 |
| onCourse-light-960x640 | 0 / 0 / 0 | false | 656x338 |
| onCourse-dark-1280x800 | 0 / 0 / 0 | false | 976x338 |
| onCourse-dark-960x640 | 0 / 0 / 0 | false | 656x338 |
| offCourse-light-1280x800 | 0 / 0 / 0 | true | 976x484 |
| offCourse-light-960x640 | 0 / 0 / 0 | true | 656x484 |
| offCourse-dark-1280x800 | 0 / 0 / 0 | true | 976x484 |
| offCourse-dark-960x640 | 0 / 0 / 0 | true | 656x484 |
| takeover-light-1280x800 | 0 / 0 / 0 | true | 976x460 |
| takeover-light-960x640 | 0 / 0 / 0 | true | 656x460 |
| takeover-dark-1280x800 | 0 / 0 / 0 | true | 976x460 |
| takeover-dark-960x640 | 0 / 0 / 0 | true | 656x460 |
| inDebt-light-1280x800 | 0 / 0 / 0 | false | 976x338 |
| inDebt-light-960x640 | 0 / 0 / 0 | false | 656x338 |
| inDebt-dark-1280x800 | 0 / 0 / 0 | false | 976x338 |
| inDebt-dark-960x640 | 0 / 0 / 0 | false | 656x338 |
| finalWarning-light-1280x800 | 0 / 0 / 0 | true | 976x484 |
| finalWarning-light-960x640 | 0 / 0 / 0 | true | 656x484 |
| finalWarning-dark-1280x800 | 0 / 0 / 0 | true | 976x484 |
| finalWarning-dark-960x640 | 0 / 0 / 0 | true | 656x484 |
| unjudged-light-1280x800 | 0 / 0 / 0 | true | 976x438 |
| unjudged-light-960x640 | 0 / 0 / 0 | true | 656x438 |
| unjudged-dark-1280x800 | 0 / 0 / 0 | true | 976x438 |
| unjudged-dark-960x640 | 0 / 0 / 0 | true | 656x438 |
| olderSave-light-1280x800 | 0 / 0 / 0 | no button | 976x254 |
| olderSave-light-960x640 | 0 / 0 / 0 | no button | 656x254 |
| olderSave-dark-1280x800 | 0 / 0 / 0 | no button | 976x254 |
| olderSave-dark-960x640 | 0 / 0 / 0 | no button | 656x254 |
| offCourse-light-1280x800-top | 0 / 0 / 0 | false | 976x362 |
| offCourse-light-960x640-top | 0 / 0 / 0 | false | 656x362 |
| offCourse-dark-1280x800-top | 0 / 0 / 0 | false | 976x362 |
| offCourse-dark-960x640-top | 0 / 0 / 0 | false | 656x362 |
| finalWarning-light-1280x800-top | 0 / 0 / 0 | false | 976x362 |
| finalWarning-light-960x640-top | 0 / 0 / 0 | false | 656x362 |
| finalWarning-dark-1280x800-top | 0 / 0 / 0 | false | 976x362 |
| finalWarning-dark-960x640-top | 0 / 0 / 0 | false | 656x362 |
| inDebt-light-1280x800-top | 0 / 0 / 0 | false | 976x338 |
| inDebt-light-960x640-top | 0 / 0 / 0 | false | 656x338 |
| inDebt-dark-1280x800-top | 0 / 0 / 0 | false | 976x338 |
| inDebt-dark-960x640-top | 0 / 0 / 0 | false | 656x338 |
| offCourse-de-960x640-top | 0 / 0 / 0 | false | 656x362 |
| offCourse-de-960x640 | 0 / 0 / 0 | true | 656x484 |
| finalWarning-de-960x640-top | 0 / 0 / 0 | false | 656x362 |
| finalWarning-de-960x640 | 0 / 0 / 0 | true | 656x484 |
| takeover-de-960x640 | 0 / 0 / 0 | true | 656x460 |
| offCourse-ru-960x640-top | 0 / 0 / 0 | false | 656x362 |
| offCourse-ru-960x640 | 0 / 0 / 0 | true | 656x484 |
| finalWarning-ru-960x640-top | 0 / 0 / 0 | false | 656x362 |
| finalWarning-ru-960x640 | 0 / 0 / 0 | true | 656x484 |
| takeover-ru-960x640 | 0 / 0 / 0 | true | 656x460 |
| alert-opened-light-960x640 | 0 / 0 / 0 | false | 656x362 |
| why-by-keyboard-light-960x640 | 0 / 0 / 0 | true | 656x484 |
| alert-opened-dark-960x640 | 0 / 0 / 0 | false | 656x362 |
| why-by-keyboard-dark-960x640 | 0 / 0 / 0 | true | 656x484 |

### Keyboard (offCourse, 960x640)

| Theme | Tabs to alert | activeElement.id after Enter | card top (px) | next Tab focuses | aria-expanded before / after Enter |
|---|---|---|---|---|---|
| light | 28 | home-board-card | 98.5 | Why the board expects this | false / true |
| dark | 28 | home-board-card | 98.5 | Why the board expects this | false / true |

Alert text: "The board has warned you over your results and the club's finances — see what it expects"

## Observations (not asked for; nothing changed)

1. The card prints the backend's `competition_name` as is (HomeBoardCard.tsx:192). In the ru shots the card says "Scotland League" while the sidebar says "Шотландия Лига": the sidebar goes through `competitionDisplayName` (dashboardHelpers.ts `clubCompetitionLabel`), the card does not. de shots also show "Scotland League" on the card.
2. In the harness the page around the card is the fresh career (1 July 2031, preseason), while the mid-season board cases are mocked. That mismatch is in the harness data.
3. The alert takes 28 Tab presses from page load (after the sidebar and header controls).
4. Opened by eye: 7 of the 58 PNGs; the rest are checked by the probes above only.

## Card text

### fixture (en; same in all 4 theme/size shots)
```
BOARD OBJECTIVES
Target: 3rd or better, or 21 points
Scotland League
0 pts from 0 played · 14 to play
The season has not started yet: nothing is judged before the first match.
Why the board expects this
Squad rated 2 of 8 by Club OVR: worth 23.7 pts
Honours: +0.3 pts
Resources: +0.2 pts
Coaching staff: +0.1 pts
Club stature: +0.1 pts
Margin the board allows: -3.5 pts
Hoped for, not judged: 6 league wins
Board satisfaction: 50%
Wage budget kept
```

### onCourse (en; same in all 4 theme/size shots)
```
BOARD OBJECTIVES
Target: 5th or better, or 52 points
Scotland League
Now 4th of 20 · 34 pts from 19 played · 19 to play
On course
34 pts from 19 judged matches. On course from 27.7 pts; the board expected 30.2.
Why the board expects this
Hoped for, not judged: 15 league wins
Board satisfaction: 50%
Wage budget kept
```

### offCourse (en; same in all 4 theme/size shots)
```
BOARD OBJECTIVES
Target: 5th or better, or 52 points
Scotland League
Now 11th of 20 · 22 pts from 19 played · 19 to play
Off course
22 pts from 19 judged matches. On course from 26.1 pts; the board expected 28.6.
The board blames your results and the club's finances.
Why the board expects this
Squad rated 6 of 20 by Club OVR: worth 54.5 pts
Last season's form: +1.5 pts
Honours: +2 pts
Resources: -1.5 pts
Coaching staff: +1 pts
Margin the board allows: -5.5 pts
Hoped for, not judged: 15 league wins
Board satisfaction: 24%
Wage budget overspent
```

### takeover (en; same in all 4 theme/size shots)
```
BOARD OBJECTIVES
Target: 21 points from the 18 matches left when you took over
Scotland League
Now 17th of 20 · 8 pts from 6 played · 12 to play
On course
8 pts from 6 judged matches. On course from 6.4 pts; the board expected 7.9.
Why the board expects this
Squad rated 6 of 20 by Club OVR: worth 22.4 pts
Last season's form: +0.7 pts
Honours: +0.8 pts
Resources: -0.2 pts
Coaching staff: +0.3 pts
Margin the board allows: -3 pts
Hoped for, not judged: 6 league wins
Board satisfaction: 50%
Wage budget kept
```

### inDebt (en; same in all 4 theme/size shots)
```
BOARD OBJECTIVES
Target: 5th or better, or 52 points
Scotland League
Now 4th of 20 · 34 pts from 19 played · 19 to play
On course
34 pts from 19 judged matches. On course from 27.7 pts; the board expected 30.2.
Why the board expects this
Hoped for, not judged: 15 league wins
Board satisfaction: 50%
Wage budget kept
```

### finalWarning (en; same in all 4 theme/size shots)
```
BOARD OBJECTIVES
Target: 5th or better, or 52 points
Scotland League
Now 4th of 20 · 34 pts from 19 played · 19 to play
On course
34 pts from 19 judged matches. On course from 27.7 pts; the board expected 30.2.
The board blames the club's finances.
Why the board expects this
Squad rated 6 of 20 by Club OVR: worth 54.5 pts
Last season's form: +1.5 pts
Honours: +2 pts
Resources: -1.5 pts
Coaching staff: +1 pts
Margin the board allows: -5.5 pts
Hoped for, not judged: 15 league wins
Board satisfaction: 17%
Wage budget overspent
```

### unjudged (en; same in all 4 theme/size shots)
```
BOARD OBJECTIVES
Target: 5th or better, or 52 points
Scotland League
Now 7th of 20 · 0 pts from 0 played · 38 to play
No match judged yet.
Why the board expects this
Squad rated 6 of 20 by Club OVR: worth 54.5 pts
Last season's form: +1.5 pts
Honours: +2 pts
Resources: -1.5 pts
Coaching staff: +1 pts
Margin the board allows: -5.5 pts
Hoped for, not judged: 15 league wins
Board satisfaction: 50%
Wage budget kept
```

### olderSave (en; same in all 4 theme/size shots)
```
BOARD OBJECTIVES
Finish in the top 8
IN PROGRESS
Win at least 14 matches
MET
Score at least 50 goals
IN PROGRESS
Keep wage spending at or below 100% of budget
IN PROGRESS
1/4 objectives met — Board satisfaction: 50%
```

### offCourse (de)
```
VORSTANDSZIELE
Ziel: 5. Platz oder besser, oder 52 Punkte
Scotland League
Aktuell 11. Platz von 20 · 22 Pkt. aus 19 Spielen · noch 19 zu spielen
Nicht auf Kurs
22 Pkt. aus 19 bewerteten Spielen. Auf Kurs ab 26,1 Pkt.; der Vorstand erwartete 28,6.
Der Vorstand macht deine Ergebnisse und die Finanzen des Vereins verantwortlich.
Warum der Vorstand das erwartet
Kader laut Vereins-OVR auf Rang 6 von 20: 54,5 Pkt. wert
Form der letzten Saison: +1,5 Pkt.
Titel: +2 Pkt.
Mittel: -1,5 Pkt.
Trainerstab: +1 Pkt.
Spielraum, den der Vorstand lässt: -5,5 Pkt.
Erhofft, nicht bewertet: 15 Ligasiege
Zufriedenheit des Vorstands: 24%
Gehaltsbudget überschritten
```

### finalWarning (de)
```
VORSTANDSZIELE
Ziel: 5. Platz oder besser, oder 52 Punkte
Scotland League
Aktuell 4. Platz von 20 · 34 Pkt. aus 19 Spielen · noch 19 zu spielen
Auf Kurs
34 Pkt. aus 19 bewerteten Spielen. Auf Kurs ab 27,7 Pkt.; der Vorstand erwartete 30,2.
Der Vorstand macht die Finanzen des Vereins verantwortlich.
Warum der Vorstand das erwartet
Kader laut Vereins-OVR auf Rang 6 von 20: 54,5 Pkt. wert
Form der letzten Saison: +1,5 Pkt.
Titel: +2 Pkt.
Mittel: -1,5 Pkt.
Trainerstab: +1 Pkt.
Spielraum, den der Vorstand lässt: -5,5 Pkt.
Erhofft, nicht bewertet: 15 Ligasiege
Zufriedenheit des Vorstands: 17%
Gehaltsbudget überschritten
```

### takeover (de)
```
VORSTANDSZIELE
Ziel: 21 Punkte aus den 18 Spielen, die bei deiner Übernahme noch übrig waren
Scotland League
Aktuell 17. Platz von 20 · 8 Pkt. aus 6 Spielen · noch 12 zu spielen
Auf Kurs
8 Pkt. aus 6 bewerteten Spielen. Auf Kurs ab 6,4 Pkt.; der Vorstand erwartete 7,9.
Warum der Vorstand das erwartet
Kader laut Vereins-OVR auf Rang 6 von 20: 22,4 Pkt. wert
Form der letzten Saison: +0,7 Pkt.
Titel: +0,8 Pkt.
Mittel: -0,2 Pkt.
Trainerstab: +0,3 Pkt.
Spielraum, den der Vorstand lässt: -3 Pkt.
Erhofft, nicht bewertet: 6 Ligasiege
Zufriedenheit des Vorstands: 50%
Gehaltsbudget eingehalten
```

### offCourse (ru)
```
ЦЕЛИ СОВЕТА ДИРЕКТОРОВ
Цель: 5-е место или выше, либо очков: 52
Scotland League
Сейчас 11-е из 20 · очков: 22, сыграно: 19 · осталось: 19
Отставание от графика
Очков: 22 в оценённых матчах (19). В графике от 26,1 очк.; совет ожидал 28,6.
Совет винит ваши результаты и финансы клуба.
Почему совет ждёт этого
Состав 6-й из 20 по OVR клуба: 54,5 очк.
Форма прошлого сезона: +1,5 очк.
Титулы: +2 очк.
Ресурсы: -1,5 очк.
Тренерский штаб: +1 очк.
Запас, который даёт совет: -5,5 очк.
Желательно, без оценки — побед в лиге: 15
Удовлетворённость совета: 24%
Бюджет зарплат превышен
```

### finalWarning (ru)
```
ЦЕЛИ СОВЕТА ДИРЕКТОРОВ
Цель: 5-е место или выше, либо очков: 52
Scotland League
Сейчас 4-е из 20 · очков: 34, сыграно: 19 · осталось: 19
В графике
Очков: 34 в оценённых матчах (19). В графике от 27,7 очк.; совет ожидал 30,2.
Совет винит финансы клуба.
Почему совет ждёт этого
Состав 6-й из 20 по OVR клуба: 54,5 очк.
Форма прошлого сезона: +1,5 очк.
Титулы: +2 очк.
Ресурсы: -1,5 очк.
Тренерский штаб: +1 очк.
Запас, который даёт совет: -5,5 очк.
Желательно, без оценки — побед в лиге: 15
Удовлетворённость совета: 17%
Бюджет зарплат превышен
```

### takeover (ru)
```
ЦЕЛИ СОВЕТА ДИРЕКТОРОВ
Цель: очков — 21 в матчах, оставшихся на момент вашего прихода (их было 18)
Scotland League
Сейчас 17-е из 20 · очков: 8, сыграно: 6 · осталось: 12
В графике
Очков: 8 в оценённых матчах (6). В графике от 6,4 очк.; совет ожидал 7,9.
Почему совет ждёт этого
Состав 6-й из 20 по OVR клуба: 22,4 очк.
Форма прошлого сезона: +0,7 очк.
Титулы: +0,8 очк.
Ресурсы: -0,2 очк.
Тренерский штаб: +0,3 очк.
Запас, который даёт совет: -3 очк.
Желательно, без оценки — побед в лиге: 6
Удовлетворённость совета: 50%
Бюджет зарплат соблюдён
```
