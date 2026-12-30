Cloud run board-10b-r14-ui-30dec: DONE

**One gate failed: `npm run build` (tsc) exits 2 on the head.** Everything else passed. All 14 faults were caught.

Head 77de8f721fcce660eb43b3940692592b92d3e815. `git merge-base --is-ancestor 45bc0d377 77de8f72`: exit 0, it contains upstream develop 45bc0d377 (which was develop's tip when fetched).

## Setup
Worked: apt install exit 0, Rust 1.95.0, node v22.24.0, `npm ci` exit 0 (10s), `npm run fixture:pages` exit 0 (205s).

## A
| command | exit | result |
|---|---|---|
| npm run format:check | 0 | 1s |
| npm run lint | 0 | 1s |
| npm run knip | 0 | 2s |
| npm run build | **2** | 24s, 6 TS errors below |
| npm exec --no -- vitest run src/i18n | 0 | Test Files 14 passed (14), Tests 101 passed (101) |
| npm test | 0 | Test Files 545 passed (545), Tests 6065 passed (6065), 352.20s |

Build errors in full:
```
src/dev/pageHarness/boardCases.ts(268,5): error TS2322: Type 'true' is not assignable to type 'false'.
src/dev/pageHarness/boardCases.ts(270,5): error TS2322: Type '"critical"' is not assignable to type '"stable"'.
src/dev/pageHarness/boardCases.ts(271,5): error TS2322: Type '"critical"' is not assignable to type '"watch"'.
src/dev/pageHarness/boardCases.ts(274,5): error TS2322: Type 'true' is not assignable to type 'false'.
src/dev/pageHarness/boardCases.ts(276,5): error TS2322: Type '"warning"' is not assignable to type '"watch"'.
src/dev/pageHarness/boardCases.ts(277,5): error TS2322: Type '"warning"' is not assignable to type '"watch"'.
```
Cause as read (not changed): `FINANCE_TROUBLE` is typed `Partial<typeof financeSnapshot>`, and the generated fixture declares `financeSnapshot` with `satisfies`, which keeps literal types (`false`, `"stable"`, `"watch"`), so the trouble values don't fit. Vitest does not type-check, so `npm test` is green. Extra, not asked: `npm exec --no -- vite build` alone exits 0.

## B (one fault at a time, only the named test files; each restored, tree clean after each)
Every quoted string matched exactly once; none skipped. In fault 12 I used the named import `{ useManagerStanding }` (the module has no default export).

| fault | file: total / failed | failing tests |
|---|---|---|
| 1 | HomeBoardCard.test.tsx: 29 / 2 (exit 1) | HomeBoardCard hopes for the wins of the matches a takeover target covers<br>HomeBoardCard hopes for the wins of the phase whose target it names |
| 2 | HomeBoardCard.test.tsx: 29 / 2 (exit 1) | HomeBoardCard keeps a finished mandate one target, with no status on its place<br>HomeBoardCard shows a mandate's saved rows as one target while the board's view is missing |
| 3 | boardPoints.test.ts: 5 / 1 (exit 1) | pointsToReach rounds a line up, so a point short of it stays short of it |
| 3 | HomeBoardCard.test.tsx: 29 / 1 (exit 1) | HomeBoardCard never gives a line the club has reached while it says off course |
| 4 | HomeBoardCard.test.tsx: 29 / 1 (exit 1) | HomeBoardCard lists reasons that add up to the target it names |
| 5 | HomeBoardCard.test.tsx: 29 / 1 (exit 1) | HomeBoardCard gives no verdict before the first match the target covers |
| 6 | Dashboard.alerts.test.tsx: 13 / 1 (exit 1) | the dashboard's alerts the board's warning is a notice while the end-of-season screen stands in Home's place |
| 7 | Dashboard.alerts.test.tsx: 13 / 1 (exit 1) | the dashboard's alerts the board's warning is a notice and not a link when Home has no board card |
| 8 | useClubAnswer.test.ts: 8 / 1 (exit 1) | useClubAnswer drops the last answer when the request that would replace it fails |
| 8 | Dashboard.alerts.test.tsx: 13 / 1 (exit 1) | the dashboard's alerts the board's warning goes from the alert and the card together when its refresh fails |
| 9 | useClubAnswer.test.ts: 8 / 3 (exit 1) | useClubAnswer ignores a late reply to a request the game has moved past, 'at the same club'<br>useClubAnswer ignores a late reply to a request the game has moved past, 'to another club'<br>useClubAnswer ignores a late reply to a request the game has moved past, 'to another career' |
| 10 | useClubAnswer.test.ts: 8 / 3 (exit 1) | useClubAnswer ignores a late reply to a request the game has moved past, 'at the same club'<br>useClubAnswer ignores a late reply to a request the game has moved past, 'to another club'<br>useClubAnswer ignores a late reply to a request the game has moved past, 'to another career' |
| 11 | Dashboard.alerts.test.tsx: 13 / 3 (exit 1) | the dashboard's alerts the board's warning is absent when the board holds none<br>the dashboard's alerts the board's warning goes from the alert and the card together when its refresh fails<br>the dashboard's alerts the board's warning is announced when it arrives and when it worsens, without moving the focus |
| 12 | Dashboard.alerts.test.tsx: 13 / 4 (exit 1) | the dashboard's alerts the board's warning says the same as the board's card, from one request<br>the dashboard's alerts the board's warning goes from the alert and the card together when its refresh fails<br>the dashboard's alerts the board's warning shares its one request with the Manager tab<br>the dashboard's alerts the board's warning is announced when it arrives and when it worsens, without moving the focus |
| 13 | boardCases.test.ts: 15 / 1 (exit 1) | boardCases gives every in-season state a target and a line the board could set |
| 14 | boardWarningAlert.test.ts: 5 / 3 (exit 1) | boardWarningAlert names the board's concern and opens its card<br>boardWarningAlert keeps the warning, leading nowhere, when Home has no card<br>boardWarningAlert follows the board's concern while the same warning stands |

First line of each failure:
```
1 HomeBoardCard.test.tsx | HomeBoardCard hopes for the wins of the matches a takeover target covers | TestingLibraryElementError: Unable to find an element with the text: Hoped for, not judged: 6 league wins. This could be because the text is broken up by multiple elements. In this case, you can provide a function for your text matcher to make your m
1 HomeBoardCard.test.tsx | HomeBoardCard hopes for the wins of the phase whose target it names | TestingLibraryElementError: Unable to find an element with the text: Hoped for, not judged: 7 league wins. This could be because the text is broken up by multiple elements. In this case, you can provide a function for your text matcher to make your m
2 HomeBoardCard.test.tsx | HomeBoardCard keeps a finished mandate one target, with no status on its place | TestingLibraryElementError: Unable to find an element with the text: Hoped for, not judged: 13 league wins. This could be because the text is broken up by multiple elements. In this case, you can provide a function for your text matcher to make your
2 HomeBoardCard.test.tsx | HomeBoardCard shows a mandate's saved rows as one target while the board's view is missing | TestingLibraryElementError: Found multiple elements with the text: In Progress
3 boardPoints.test.ts | pointsToReach rounds a line up, so a point short of it stays short of it | AssertionError: expected 1 to be 1.1 // Object.is equality
3 HomeBoardCard.test.tsx | HomeBoardCard never gives a line the club has reached while it says off course | TestingLibraryElementError: Unable to find an element with the text: 1 pts from 1 judged matches. On course from 1.1 pts; the board expected 1.1.. This could be because the text is broken up by multiple elements. In this case, you can provide a funct
4 HomeBoardCard.test.tsx | HomeBoardCard lists reasons that add up to the target it names | AssertionError: expected [ 52.4, 1.1, -0.4, -5.2 ] to deeply equal [ 52.4, 1.2, -0.4, -5.2 ]
5 HomeBoardCard.test.tsx | HomeBoardCard gives no verdict before the first match the target covers | TestingLibraryElementError: Unable to find an element with the text: The first match this target covers is still to come.. This could be because the text is broken up by multiple elements. In this case, you can provide a function for your text matche
6 Dashboard.alerts.test.tsx | the dashboard's alerts the board's warning is a notice while the end-of-season screen stands in Home's place | Error: expect(element).not.toBeInTheDocument()
7 Dashboard.alerts.test.tsx | the dashboard's alerts the board's warning is a notice and not a link when Home has no board card | Error: expect(element).not.toBeInTheDocument()
8 useClubAnswer.test.ts | useClubAnswer drops the last answer when the request that would replace it fails | AssertionError: expected 'warned' to be null
8 Dashboard.alerts.test.tsx | the dashboard's alerts the board's warning goes from the alert and the card together when its refresh fails | TestingLibraryElementError: Found multiple elements with the text: /The board has warned you/
9 useClubAnswer.test.ts | useClubAnswer ignores a late reply to a request the game has moved past, 'at the same club' | AssertionError: answer: expected 'warned' to be 'satisfied' // Object.is equality
9 useClubAnswer.test.ts | useClubAnswer ignores a late reply to a request the game has moved past, 'to another club' | AssertionError: answer: expected null to be 'satisfied' // Object.is equality
9 useClubAnswer.test.ts | useClubAnswer ignores a late reply to a request the game has moved past, 'to another career' | AssertionError: answer: expected null to be 'satisfied' // Object.is equality
10 useClubAnswer.test.ts | useClubAnswer ignores a late reply to a request the game has moved past, 'at the same club' | AssertionError: failure: expected null to be 'satisfied' // Object.is equality
10 useClubAnswer.test.ts | useClubAnswer ignores a late reply to a request the game has moved past, 'to another club' | AssertionError: failure: expected null to be 'satisfied' // Object.is equality
10 useClubAnswer.test.ts | useClubAnswer ignores a late reply to a request the game has moved past, 'to another career' | AssertionError: failure: expected null to be 'satisfied' // Object.is equality
11 Dashboard.alerts.test.tsx | the dashboard's alerts the board's warning is absent when the board holds none | TestingLibraryElementError: Unable to find an accessible element with the role "status"
11 Dashboard.alerts.test.tsx | the dashboard's alerts the board's warning goes from the alert and the card together when its refresh fails | TestingLibraryElementError: Unable to find an accessible element with the role "status"
11 Dashboard.alerts.test.tsx | the dashboard's alerts the board's warning is announced when it arrives and when it worsens, without moving the focus | TestingLibraryElementError: Unable to find an accessible element with the role "status"
12 Dashboard.alerts.test.tsx | the dashboard's alerts the board's warning says the same as the board's card, from one request | Error: expect(received).toBeInTheDocument()
12 Dashboard.alerts.test.tsx | the dashboard's alerts the board's warning goes from the alert and the card together when its refresh fails | Error: expect(element).toHaveTextContent()
12 Dashboard.alerts.test.tsx | the dashboard's alerts the board's warning shares its one request with the Manager tab | AssertionError: expected [ [ 'get_manager_standing' ], …(1) ] to have a length of 1 but got 2
12 Dashboard.alerts.test.tsx | the dashboard's alerts the board's warning is announced when it arrives and when it worsens, without moving the focus | Error: expect(element).toHaveTextContent()
13 boardCases.test.ts | boardCases gives every in-season state a target and a line the board could set | AssertionError: offCourse: expected 5.5 to be 4.5 // Object.is equality
14 boardWarningAlert.test.ts | boardWarningAlert names the board's concern and opens its card | AssertionError: expected { id: 'board_warning', …(4) } to deeply equal { id: 'board_warning', …(4) }
14 boardWarningAlert.test.ts | boardWarningAlert keeps the warning, leading nowhere, when Home has no card | AssertionError: expected { id: 'board_warning', …(3) } to deeply equal { id: 'board_warning', …(3) }
14 boardWarningAlert.test.ts | boardWarningAlert follows the board's concern while the same warning stands | AssertionError: expected [ …(3) ] to deeply equal [ …(3) ]
```

## C
Screenshots in `shots/` (68 PNGs: the 66 from the untouched head and 2 noCard), deviceScaleFactor 1.

- `window.__pageHarness.unanswered`: `[]` for all 68 shots. `pastEdge()`: `[]` for all 68. Console errors and page errors: none on all 68.
- document.activeElement.id after clicking the alert: light `home-board-card`, dark `home-board-card`. From Squad: mouse `home-board-card`, keyboard `home-board-card` (reached by 21 Tabs). Before each, the page title was Squad and no card was in the DOM.
- Reasons button by keyboard (onCourse): reached by 40 Tabs, Enter gave aria-expanded `true` (light) and `true` (dark).
- Each board with a mandate has exactly one button in the card; olderSave has none.
- noCard patch (both themes): no `#home-board-card`; the board's alert is **not** a button (0 buttons with that text), it is a `<p>` notice. boardCases.ts restored with git checkout.
- Observed: in the unscrolled 'top' shots the card is below the fold. Its top edge is at 1493–2099 px (viewport 800 or 640). The harness career is in preseason (1 July) while the board cases are mid-season.

## Alerts per board and language (in order)
- fixture/en: (none)
- onCourse/en: (none)
- offCourse/en: [button] The board has warned you. What concerns it now: your results and the club's finances ‖ [button] Wage bill at 104% of budget
- takeover/en: (none)
- inDebt/en: [button] Finances critical — balance -€1.3M, runway 0 week(s)
- finalWarning/en: [button] You are on a final warning from the board. What concerns it now: the club's finances ‖ [button] Wage bill at 104% of budget
- unjudged/en: (none)
- olderSave/en: [button] The board has warned you. What concerns it now: your results
- offCourse/de: [button] Der Vorstand hat dich verwarnt. Sorge bereiten ihm jetzt deine Ergebnisse und die Vereinsfinanzen ‖ [button] Lohnkosten bei 104% des Budgets
- offCourse/ru: [button] Совет вынес вам предупреждение. Сейчас его беспокоят ваши результаты и финансы клуба ‖ [button] Фонд зарплат съедает 104% бюджета
- finalWarning/de: [button] Letzte Warnung des Vorstands. Sorge bereiten ihm jetzt die Vereinsfinanzen ‖ [button] Lohnkosten bei 104% des Budgets
- finalWarning/ru: [button] Последнее предупреждение совета. Сейчас его беспокоят финансы клуба ‖ [button] Фонд зарплат съедает 104% бюджета
- takeover/de: (none)
- takeover/ru: (none)
- offCourse/fr: [button] Avertissement du conseil. Ce qui l'inquiète à présent : vos résultats et la situation financière du club ‖ [button] Masse salariale à 104% du budget
- offCourse/cs: [button] Vedení vás varovalo. Nyní ho znepokojují vaše výsledky a finance klubu ‖ [button] Platový rozpočet je na 104 %
- offCourse/tr: [button] Yönetim sizi uyardı. Şu anki endişesi: sonuçlarınız ve kulübün mali durumu ‖ [button] Maaş yükü bütçenin %104'i seviyesinde
- offCourse/zh-CN: [button] 董事会已向你发出警告。目前令其担忧的是你的战绩和俱乐部的财务 ‖ [button] 工资支出已达预算的 104%
- olderSave/de: [button] Der Vorstand hat dich verwarnt. Sorge bereiten ihm jetzt deine Ergebnisse
- noCard/en: [notice] The board has warned you. What concerns it now: your results

## Hidden [role=status].sr-only text
- fixture/en: ""
- onCourse/en: ""
- offCourse/en: "The board has warned you. What concerns it now: your results and the club's finances"
- takeover/en: ""
- inDebt/en: ""
- finalWarning/en: "You are on a final warning from the board. What concerns it now: the club's finances"
- unjudged/en: ""
- olderSave/en: "The board has warned you. What concerns it now: your results"
- offCourse/de: "Der Vorstand hat dich verwarnt. Sorge bereiten ihm jetzt deine Ergebnisse und die Vereinsfinanzen"
- offCourse/ru: "Совет вынес вам предупреждение. Сейчас его беспокоят ваши результаты и финансы клуба"
- finalWarning/de: "Letzte Warnung des Vorstands. Sorge bereiten ihm jetzt die Vereinsfinanzen"
- finalWarning/ru: "Последнее предупреждение совета. Сейчас его беспокоят финансы клуба"
- takeover/de: ""
- takeover/ru: ""
- offCourse/fr: "Avertissement du conseil. Ce qui l'inquiète à présent : vos résultats et la situation financière du club"
- offCourse/cs: "Vedení vás varovalo. Nyní ho znepokojují vaše výsledky a finance klubu"
- offCourse/tr: "Yönetim sizi uyardı. Şu anki endişesi: sonuçlarınız ve kulübün mali durumu"
- offCourse/zh-CN: "董事会已向你发出警告。目前令其担忧的是你的战绩和俱乐部的财务"
- olderSave/de: "Der Vorstand hat dich verwarnt. Sorge bereiten ihm jetzt deine Ergebnisse"
- noCard/en: "The board has warned you. What concerns it now: your results"

## Card text (reasons opened wherever the card has the button; closed, the reason lines are hidden)

### fixture/en
```
BOARD OBJECTIVES
Target: 3rd or better, or 21 points
Scotland League
0 pts from 0 played · 14 to play
The first match this target covers is still to come.
Why the board expects this
Squad rated 2 of 8 by Club OVR: worth 23.7 pts
Honours: +0.3 pts
Resources: +0.2 pts
Coaching staff: +0.1 pts
Club stature: +0.1 pts
Margin the board allows: -3.4 pts
Hoped for, not judged: 6 league wins
Board satisfaction: 50%
Wage budget kept
```

### onCourse/en
```
BOARD OBJECTIVES
Target: 5th or better, or 53 points
Scotland League
Now 4th of 20 · 34 pts from 19 played · 19 to play
On course
34 pts from 19 judged matches. On course from 28 pts; the board expected 30.2.
Why the board expects this
Squad rated 6 of 20 by Club OVR: worth 54.5 pts
Last season's form: +1.5 pts
Honours: +2 pts
Resources: -1.5 pts
Coaching staff: +1 pts
Margin the board allows: -4.5 pts
Hoped for, not judged: 15 league wins
Board satisfaction: 55%
Wage budget kept
```

### offCourse/en
```
BOARD OBJECTIVES
Target: 5th or better, or 53 points
Scotland League
Now 16th of 20 · 18 pts from 19 played · 19 to play
Off course
18 pts from 19 judged matches. On course from 26.4 pts; the board expected 28.6.
The board blames your results and the club's finances.
Why the board expects this
Squad rated 6 of 20 by Club OVR: worth 54.5 pts
Last season's form: +1.5 pts
Honours: +2 pts
Resources: -1.5 pts
Coaching staff: +1 pts
Margin the board allows: -4.5 pts
Hoped for, not judged: 15 league wins
Board satisfaction: 23%
Wage budget overspent
```

### takeover/en
```
BOARD OBJECTIVES
Target: 21 points from the 18 matches left when you took over
Scotland League
Now 17th of 20 · 8 pts from 6 played · 12 to play
On course
8 pts from 6 judged matches. On course from 6.9 pts; the board expected 7.9.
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

### inDebt/en
```
BOARD OBJECTIVES
Target: 5th or better, or 53 points
Scotland League
Now 4th of 20 · 34 pts from 19 played · 19 to play
On course
34 pts from 19 judged matches. On course from 28 pts; the board expected 30.2.
Why the board expects this
Squad rated 6 of 20 by Club OVR: worth 54.5 pts
Last season's form: +1.5 pts
Honours: +2 pts
Resources: -1.5 pts
Coaching staff: +1 pts
Margin the board allows: -4.5 pts
Hoped for, not judged: 15 league wins
Board satisfaction: 40%
Wage budget kept
```

### finalWarning/en
```
BOARD OBJECTIVES
Target: 5th or better, or 53 points
Scotland League
Now 4th of 20 · 34 pts from 19 played · 19 to play
On course
34 pts from 19 judged matches. On course from 28 pts; the board expected 30.2.
The board blames the club's finances.
Why the board expects this
Squad rated 6 of 20 by Club OVR: worth 54.5 pts
Last season's form: +1.5 pts
Honours: +2 pts
Resources: -1.5 pts
Coaching staff: +1 pts
Margin the board allows: -4.5 pts
Hoped for, not judged: 15 league wins
Board satisfaction: 17%
Wage budget overspent
```

### unjudged/en
```
BOARD OBJECTIVES
Target: 5th or better, or 53 points
Scotland League
Now 7th of 20 · 0 pts from 0 played · 38 to play
No match judged yet.
Why the board expects this
Squad rated 6 of 20 by Club OVR: worth 54.5 pts
Last season's form: +1.5 pts
Honours: +2 pts
Resources: -1.5 pts
Coaching staff: +1 pts
Margin the board allows: -4.5 pts
Hoped for, not judged: 15 league wins
Board satisfaction: 50%
Wage budget kept
```

### olderSave/en
```
BOARD OBJECTIVES
The board blames your results.
Finish in the top 8
IN PROGRESS
Win at least 14 matches
MET
Score at least 50 goals
IN PROGRESS
Keep wage spending at or below 100% of budget
IN PROGRESS
1/4 objectives met — Board satisfaction: 22%
```

### offCourse/de
```
VORSTANDSZIELE
Ziel: 5. Platz oder besser, oder 53 Punkte
Schottland Liga
Aktuell 16. Platz von 20 · 18 Pkt. aus 19 Spielen · noch 19 zu spielen
Nicht auf Kurs
18 Pkt. aus 19 bewerteten Spielen. Auf Kurs ab 26,4 Pkt.; der Vorstand erwartete 28,6.
Der Vorstand macht deine Ergebnisse und die Finanzen des Vereins verantwortlich.
Warum der Vorstand das erwartet
Kader laut Vereins-OVR auf Rang 6 von 20: 54,5 Pkt. wert
Form der letzten Saison: +1,5 Pkt.
Titel: +2 Pkt.
Mittel: -1,5 Pkt.
Trainerstab: +1 Pkt.
Spielraum, den der Vorstand lässt: -4,5 Pkt.
Erhofft, nicht bewertet: 15 Ligasiege
Zufriedenheit des Vorstands: 23%
Gehaltsbudget überschritten
```

### offCourse/ru
```
ЦЕЛИ СОВЕТА ДИРЕКТОРОВ
Цель: 5-е место или выше, либо очков: 53
Шотландия Лига
Сейчас 16-е из 20 · очков: 18, сыграно: 19 · осталось: 19
Отставание от графика
Очков: 18 в оценённых матчах (19). В графике от 26,4 очк.; совет ожидал 28,6.
Совет винит ваши результаты и финансы клуба.
Почему совет ждёт этого
Состав 6-й из 20 по OVR клуба: 54,5 очк.
Форма прошлого сезона: +1,5 очк.
Титулы: +2 очк.
Ресурсы: -1,5 очк.
Тренерский штаб: +1 очк.
Запас, который даёт совет: -4,5 очк.
Желательно, без оценки — побед в лиге: 15
Удовлетворённость совета: 23%
Бюджет зарплат превышен
```

### finalWarning/de
```
VORSTANDSZIELE
Ziel: 5. Platz oder besser, oder 53 Punkte
Schottland Liga
Aktuell 4. Platz von 20 · 34 Pkt. aus 19 Spielen · noch 19 zu spielen
Auf Kurs
34 Pkt. aus 19 bewerteten Spielen. Auf Kurs ab 28 Pkt.; der Vorstand erwartete 30,2.
Der Vorstand macht die Finanzen des Vereins verantwortlich.
Warum der Vorstand das erwartet
Kader laut Vereins-OVR auf Rang 6 von 20: 54,5 Pkt. wert
Form der letzten Saison: +1,5 Pkt.
Titel: +2 Pkt.
Mittel: -1,5 Pkt.
Trainerstab: +1 Pkt.
Spielraum, den der Vorstand lässt: -4,5 Pkt.
Erhofft, nicht bewertet: 15 Ligasiege
Zufriedenheit des Vorstands: 17%
Gehaltsbudget überschritten
```

### finalWarning/ru
```
ЦЕЛИ СОВЕТА ДИРЕКТОРОВ
Цель: 5-е место или выше, либо очков: 53
Шотландия Лига
Сейчас 4-е из 20 · очков: 34, сыграно: 19 · осталось: 19
В графике
Очков: 34 в оценённых матчах (19). В графике от 28 очк.; совет ожидал 30,2.
Совет винит финансы клуба.
Почему совет ждёт этого
Состав 6-й из 20 по OVR клуба: 54,5 очк.
Форма прошлого сезона: +1,5 очк.
Титулы: +2 очк.
Ресурсы: -1,5 очк.
Тренерский штаб: +1 очк.
Запас, который даёт совет: -4,5 очк.
Желательно, без оценки — побед в лиге: 15
Удовлетворённость совета: 17%
Бюджет зарплат превышен
```

### takeover/de
```
VORSTANDSZIELE
Ziel: 21 Punkte aus den 18 Spielen, die bei deiner Übernahme noch übrig waren
Schottland Liga
Aktuell 17. Platz von 20 · 8 Pkt. aus 6 Spielen · noch 12 zu spielen
Auf Kurs
8 Pkt. aus 6 bewerteten Spielen. Auf Kurs ab 6,9 Pkt.; der Vorstand erwartete 7,9.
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

### takeover/ru
```
ЦЕЛИ СОВЕТА ДИРЕКТОРОВ
Цель: очков — 21 в матчах, оставшихся на момент вашего прихода (их было 18)
Шотландия Лига
Сейчас 17-е из 20 · очков: 8, сыграно: 6 · осталось: 12
В графике
Очков: 8 в оценённых матчах (6). В графике от 6,9 очк.; совет ожидал 7,9.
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

### offCourse/fr
```
OBJECTIFS DU CONSEIL
Objectif : 5e place ou mieux, ou 53 points
Championnat de Écosse
Actuellement 16e sur 20 · 18 pts en 19 matchs · 19 à jouer
En retard
18 pts sur 19 matchs jugés. Dans les temps à partir de 26,4 pts ; le conseil en attendait 28,6.
Le conseil met en cause vos résultats et les finances du club.
Pourquoi le conseil attend cela
Effectif classé 6 sur 20 selon l'OVR du club : vaut 54,5 pts
Forme de la saison passée : +1,5 pts
Palmarès : +2 pts
Moyens : -1,5 pts
Staff technique : +1 pts
Marge accordée par le conseil : -4,5 pts
Souhaité, non évalué : 15 victoires en championnat
Satisfaction du conseil : 23%
Budget salaires dépassé
```

### offCourse/cs
```
CÍLE VEDENÍ
Cíl: 5. místo nebo lepší, nebo bodů: 53
Skotsko lize
Nyní 16. z 20 · bodů: 18, odehráno: 19 · zbývá: 19
Mimo plán
Bodů: 18 z hodnocených zápasů (počet: 19). V plánu od 26,4 b.; vedení čekalo 28,6.
Vedení viní vaše výsledky a finance klubu.
Proč to vedení očekává
Kádr podle hodnocení klubu na 6. místě z 20: 54,5 b.
Forma minulé sezóny: +1,5 b.
Trofeje: +2 b.
Prostředky: -1,5 b.
Realizační tým: +1 b.
Rezerva, kterou vedení připouští: -4,5 b.
Žádoucí, nehodnotí se — ligových výher: 15
Spokojenost vedení: 23 %
Mzdový rozpočet překročen
```

### offCourse/tr
```
YÖNETIM HEDEFLERI
Hedef: 5. sıra veya daha iyisi ya da 53 puan
İskoçya Ligi
Şu an 20 takım içinde 16. · 19 maçta 18 puan · 19 maç kaldı
Hedefin gerisinde
Değerlendirilen 19 maçta 18 puan. 26,4 puandan itibaren hedef doğrultusunda; yönetim 28,6 bekliyordu.
Yönetim sonuçlarınızı ve kulübün mali durumunu sorumlu tutuyor.
Yönetim bunu neden bekliyor
Kadro, kulüp OVR'sine göre 20 takım içinde 6. sırada: 54,5 puan değerinde
Geçen sezonun formu: +1,5 puan
Kupalar: +2 puan
Kaynaklar: -1,5 puan
Teknik ekip: +1 puan
Yönetimin tanıdığı pay: -4,5 puan
İstenen, değerlendirilmez: 15 lig galibiyeti
Yönetim memnuniyeti: %23
Maaş bütçesi aşıldı
```

### offCourse/zh-CN
```
董事会目标
目标：第5名或更好，或拿到 53 分
苏格兰联赛
目前 20 队中排第16 · 19 场得 18 分 · 还剩 19 场
进度落后
评判过的 19 场比赛得 18 分。达到 26.4 分即为达标；董事会预期 28.6 分。
董事会归咎于你的战绩和俱乐部的财务。
董事会为何有此期望
按俱乐部综合，阵容在 20 队中排第 6：价值 54.5 分
上赛季状态：+1.5 分
荣誉：+2 分
资源：-1.5 分
教练组：+1 分
董事会允许的余量：-4.5 分
期望但不考核：15 场联赛胜利
董事会满意度：23%
薪资预算已超支
```

### olderSave/de
```
VORSTANDSZIELE
Der Vorstand macht deine Ergebnisse verantwortlich.
Beende die Saison unter den Top 8
IN BEARBEITUNG
Gewinne mindestens 14 Spiele
ERFÜLLT
Erziele mindestens 50 Tore
IN BEARBEITUNG
Halte die Lohnausgaben bei höchstens 100 % des Budgets
IN BEARBEITUNG
1/4 Ziele erreicht — Zufriedenheit des Vorstands: 22%
```
