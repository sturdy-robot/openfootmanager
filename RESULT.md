Cloud run board-10b-r16-ui-30dec: DONE

Head 8e21b6741618b9e7abc2c506b82a6a19f1b0121c (wip/1512-board-r16). `git merge-base --is-ancestor 08e840089 <head>`: exit 0, **it does contain it**. Setup worked (apt 0, npm ci 0, Rust 1.95.0 auto-installed, Node v22.24.0). Nothing fixed; tree clean after every step. This branch sits on the start commit ae5e94e, not on the tested head.

## A (all pass, no failures)
| command | exit | result |
|---|---|---|
| npm run fixture:pages | 0 | 3m22.776s (ts-rs "failed to parse serde attribute" warnings) |
| npm run format:check | 0 | Checked 1286 files, no fixes |
| npm run lint | 0 | Checked 1288 files; Found 161 infos |
| npm run knip | 0 | 2 configuration hints (tailwindcss, .css) |
| npm run build | 0 | 24s |
| vitest run src/i18n | 0 | 14 files, 101 tests passed |
| npm test | 0 | 545 files, 6076 tests passed, 339.84s |

## B (11/11 caught; every string matched exactly once, none skipped; each vitest exit 1)
| # | passed/failed | failing tests |
|---|---|---|
| 1 | 29/2 | says off course in words with the guard's own numbers; never gives a line the club has reached while it says off course |
| 2 | 18/1 | leads to the board's card in a career loaded during another's ceremony |
| 3 | 18/1 | keeps a career's ceremony when an older career's rollover reports late |
| 4 | 29/2 | never shows an earlier phase's target as the current one; says the target can't be shown only once the requests have failed |
| 5 | 30/1 | says the target can't be shown only once the requests have failed |
| 6 | 9/3 | forgets an answer once left behind by another 'club'; forgets an answer once left behind by another 'career'; forgets an answer once left behind by another 'spell out of work' |
| 7 | 11/1 | is settled once a request has come back, even with a failure |
| 8 | 15/4 | shares its one request with the Manager tab; is announced when it arrives and when it worsens, without moving the focus; is not announced again when only the board's concern moves; is not announced again when an answer returns after a failure |
| 9 | 18/1 | is not announced again when an answer returns after a failure |
| 10 | 16/1 | keeps every factor of the ambition within what the board can ask |
| 11 | 16/1 | meets no saved row before the season is over (1 match inside mandateRows, 1 in file) |

## C (59 PNGs in shots/)
- All 59 shots: `__pageHarness.unanswered` = [], `pastEdge()` = [], console errors (and page errors) = none.
- document.activeElement.id: alert-from-squad mouse = `home-board-card`; keyboard = `home-board-card`; alert-opened light and dark = `home-board-card`. The card was not in the DOM on Squad before the alert was used.
- why-by-keyboard (both themes): reached the button with 40 Tab presses, Enter, aria-expanded="true".
- Every card with a mandate view has exactly one button; the targetUnavailable card has none, so its element shots have nothing to click.
- **targetUnavailable: the card shows no 31, no 9 wins and no count** (no "Objectives met: x of y", no wins line) in en, de, ru, fr. The only number is satisfaction 23%. boardCases.ts restored (git checkout).
- The first pass caught the reasons chevron mid-rotation, so the main set was retaken with a 500 ms wait after the click. Card, alert and status text were identical between passes.

Seen while shooting (observations, not failures):
- fr card says "Championnat de Écosse"; cs says "Skotsko lize". Both are the league name under the target.
- tr card heading is drawn "YÖNETIM HEDEFLERI" (capital I without the dot; Turkish would be "YÖNETİM HEDEFLERİ"), seen in offCourse-tr-960x640.png.
- The harness page behind the patched board is the fresh 1 July career (pre-season panel; inbox message quoting "top 3 ... 21 league points"), which disagrees with the card's mid-season numbers.

## Text
Card text is with the reasons opened where there is a button (closed, it lacks the lines between "Why..." and "Hoped for..."). Status = hidden [role=status].sr-only; "" means empty.

### onCourse / en
- Alerts: none
- Status: ""

```
BOARD OBJECTIVES
Target: 5th or better, or 53 points
Scotland League
Now 4th of 20 · 34 pts from 19 played · 19 to play
On course
34 pts from 19 judged matches. On course from 28 pts; the board expected 30.2.
Why the board expects this
Squad rated 6 of 20 by Club OVR: worth 55.9 pts
Last season's form: +1.5 pts
Honours: +0.5 pts
Resources: -0.7 pts
Coaching staff: +0.3 pts
Margin the board allows: -4.5 pts
Hoped for, not judged: 15 league wins
Board satisfaction: 55%
Wage budget kept
```

### offCourse / en
- Alerts: The board has warned you. What concerns it now: your results and the club's finances | Wage bill at 104% of budget
- Status: "The board has warned you."

```
BOARD OBJECTIVES
Target: 5th or better, or 53 points
Scotland League
Now 16th of 20 · 18 pts from 19 played · 19 to play
Off course
18 pts from 19 judged matches. On course from 27 pts; the board expected 28.6.
The board blames your results and the club's finances.
Why the board expects this
Squad rated 6 of 20 by Club OVR: worth 55.9 pts
Last season's form: +1.5 pts
Honours: +0.5 pts
Resources: -0.7 pts
Coaching staff: +0.3 pts
Margin the board allows: -4.5 pts
Hoped for, not judged: 15 league wins
Board satisfaction: 23%
Wage budget overspent
```

### takeover / en
- Alerts: none
- Status: ""

```
BOARD OBJECTIVES
Target: 21 points from the 18 matches left when you took over
Scotland League
Now 17th of 20 · 8 pts from 6 played · 12 to play
On course
8 pts from 6 judged matches. On course from 7 pts; the board expected 7.9.
Why the board expects this
Squad rated 6 of 20 by Club OVR: worth 23.2 pts
Last season's form: +0.7 pts
Honours: +0.3 pts
Resources: -0.3 pts
Coaching staff: +0.1 pts
Margin the board allows: -3 pts
Hoped for, not judged: 6 league wins
Board satisfaction: 50%
Wage budget kept
```

### inDebt / en
- Alerts: Finances critical — balance -€1.3M, runway 0 week(s)
- Status: ""

```
BOARD OBJECTIVES
Target: 5th or better, or 53 points
Scotland League
Now 4th of 20 · 34 pts from 19 played · 19 to play
On course
34 pts from 19 judged matches. On course from 28 pts; the board expected 30.2.
Why the board expects this
Squad rated 6 of 20 by Club OVR: worth 55.9 pts
Last season's form: +1.5 pts
Honours: +0.5 pts
Resources: -0.7 pts
Coaching staff: +0.3 pts
Margin the board allows: -4.5 pts
Hoped for, not judged: 15 league wins
Board satisfaction: 40%
Wage budget kept
```

### finalWarning / en
- Alerts: You are on a final warning from the board. What concerns it now: the club's finances | Wage bill at 104% of budget
- Status: "You are on a final warning."

```
BOARD OBJECTIVES
Target: 5th or better, or 53 points
Scotland League
Now 4th of 20 · 34 pts from 19 played · 19 to play
On course
34 pts from 19 judged matches. On course from 28 pts; the board expected 30.2.
The board blames the club's finances.
Why the board expects this
Squad rated 6 of 20 by Club OVR: worth 55.9 pts
Last season's form: +1.5 pts
Honours: +0.5 pts
Resources: -0.7 pts
Coaching staff: +0.3 pts
Margin the board allows: -4.5 pts
Hoped for, not judged: 15 league wins
Board satisfaction: 17%
Wage budget overspent
```

### offCourse / de
- Alerts: Der Vorstand hat dich verwarnt. Sorge bereiten ihm jetzt deine Ergebnisse und die Vereinsfinanzen | Lohnkosten bei 104% des Budgets
- Status: "Der Vorstand hat dich verwarnt."

```
VORSTANDSZIELE
Ziel: 5. Platz oder besser, oder 53 Punkte
Schottland Liga
Aktuell 16. Platz von 20 · 18 Pkt. aus 19 Spielen · noch 19 zu spielen
Nicht auf Kurs
18 Pkt. aus 19 bewerteten Spielen. Auf Kurs ab 27 Pkt.; der Vorstand erwartete 28,6.
Der Vorstand macht deine Ergebnisse und die Finanzen des Vereins verantwortlich.
Warum der Vorstand das erwartet
Kader laut Vereins-OVR auf Rang 6 von 20: 55,9 Pkt. wert
Form der letzten Saison: +1,5 Pkt.
Titel: +0,5 Pkt.
Mittel: -0,7 Pkt.
Trainerstab: +0,3 Pkt.
Spielraum, den der Vorstand lässt: -4,5 Pkt.
Erhofft, nicht bewertet: 15 Ligasiege
Zufriedenheit des Vorstands: 23%
Gehaltsbudget überschritten
```

### offCourse / ru
- Alerts: Совет вынес вам предупреждение. Сейчас его беспокоят ваши результаты и финансы клуба | Фонд зарплат съедает 104% бюджета
- Status: "Совет директоров вынес вам предупреждение."

```
ЦЕЛИ СОВЕТА ДИРЕКТОРОВ
Цель: 5-е место или выше, либо очков: 53
Шотландия Лига
Сейчас 16-е из 20 · очков: 18, сыграно: 19 · осталось: 19
Отставание от графика
Очков: 18 в оценённых матчах (19). В графике от 27 очк.; совет ожидал 28,6.
Совет винит ваши результаты и финансы клуба.
Почему совет ждёт этого
Состав 6-й из 20 по OVR клуба: 55,9 очк.
Форма прошлого сезона: +1,5 очк.
Титулы: +0,5 очк.
Ресурсы: -0,7 очк.
Тренерский штаб: +0,3 очк.
Запас, который даёт совет: -4,5 очк.
Желательно, без оценки — побед в лиге: 15
Удовлетворённость совета: 23%
Бюджет зарплат превышен
```

### finalWarning / de
- Alerts: Letzte Warnung des Vorstands. Sorge bereiten ihm jetzt die Vereinsfinanzen | Lohnkosten bei 104% des Budgets
- Status: "Du hast eine letzte Verwarnung erhalten."

```
VORSTANDSZIELE
Ziel: 5. Platz oder besser, oder 53 Punkte
Schottland Liga
Aktuell 4. Platz von 20 · 34 Pkt. aus 19 Spielen · noch 19 zu spielen
Auf Kurs
34 Pkt. aus 19 bewerteten Spielen. Auf Kurs ab 28 Pkt.; der Vorstand erwartete 30,2.
Der Vorstand macht die Finanzen des Vereins verantwortlich.
Warum der Vorstand das erwartet
Kader laut Vereins-OVR auf Rang 6 von 20: 55,9 Pkt. wert
Form der letzten Saison: +1,5 Pkt.
Titel: +0,5 Pkt.
Mittel: -0,7 Pkt.
Trainerstab: +0,3 Pkt.
Spielraum, den der Vorstand lässt: -4,5 Pkt.
Erhofft, nicht bewertet: 15 Ligasiege
Zufriedenheit des Vorstands: 17%
Gehaltsbudget überschritten
```

### finalWarning / ru
- Alerts: Последнее предупреждение совета. Сейчас его беспокоят финансы клуба | Фонд зарплат съедает 104% бюджета
- Status: "Вы получили последнее предупреждение."

```
ЦЕЛИ СОВЕТА ДИРЕКТОРОВ
Цель: 5-е место или выше, либо очков: 53
Шотландия Лига
Сейчас 4-е из 20 · очков: 34, сыграно: 19 · осталось: 19
В графике
Очков: 34 в оценённых матчах (19). В графике от 28 очк.; совет ожидал 30,2.
Совет винит финансы клуба.
Почему совет ждёт этого
Состав 6-й из 20 по OVR клуба: 55,9 очк.
Форма прошлого сезона: +1,5 очк.
Титулы: +0,5 очк.
Ресурсы: -0,7 очк.
Тренерский штаб: +0,3 очк.
Запас, который даёт совет: -4,5 очк.
Желательно, без оценки — побед в лиге: 15
Удовлетворённость совета: 17%
Бюджет зарплат превышен
```

### takeover / de
- Alerts: none
- Status: ""

```
VORSTANDSZIELE
Ziel: 21 Punkte aus den 18 Spielen, die bei deiner Übernahme noch übrig waren
Schottland Liga
Aktuell 17. Platz von 20 · 8 Pkt. aus 6 Spielen · noch 12 zu spielen
Auf Kurs
8 Pkt. aus 6 bewerteten Spielen. Auf Kurs ab 7 Pkt.; der Vorstand erwartete 7,9.
Warum der Vorstand das erwartet
Kader laut Vereins-OVR auf Rang 6 von 20: 23,2 Pkt. wert
Form der letzten Saison: +0,7 Pkt.
Titel: +0,3 Pkt.
Mittel: -0,3 Pkt.
Trainerstab: +0,1 Pkt.
Spielraum, den der Vorstand lässt: -3 Pkt.
Erhofft, nicht bewertet: 6 Ligasiege
Zufriedenheit des Vorstands: 50%
Gehaltsbudget eingehalten
```

### takeover / ru
- Alerts: none
- Status: ""

```
ЦЕЛИ СОВЕТА ДИРЕКТОРОВ
Цель: очков — 21 в матчах, оставшихся на момент вашего прихода (их было 18)
Шотландия Лига
Сейчас 17-е из 20 · очков: 8, сыграно: 6 · осталось: 12
В графике
Очков: 8 в оценённых матчах (6). В графике от 7 очк.; совет ожидал 7,9.
Почему совет ждёт этого
Состав 6-й из 20 по OVR клуба: 23,2 очк.
Форма прошлого сезона: +0,7 очк.
Титулы: +0,3 очк.
Ресурсы: -0,3 очк.
Тренерский штаб: +0,1 очк.
Запас, который даёт совет: -3 очк.
Желательно, без оценки — побед в лиге: 6
Удовлетворённость совета: 50%
Бюджет зарплат соблюдён
```

### offCourse / fr
- Alerts: Avertissement du conseil. Ce qui l'inquiète à présent : vos résultats et la situation financière du club | Masse salariale à 104% du budget
- Status: "La direction vous a adressé un avertissement."

```
OBJECTIFS DU CONSEIL
Objectif : 5e place ou mieux, ou 53 points
Championnat de Écosse
Actuellement 16e sur 20 · 18 pts en 19 matchs · 19 à jouer
En retard
18 pts sur 19 matchs jugés. Dans les temps à partir de 27 pts ; le conseil en attendait 28,6.
Le conseil met en cause vos résultats et les finances du club.
Pourquoi le conseil attend cela
Effectif classé 6 sur 20 selon l'OVR du club : vaut 55,9 pts
Forme de la saison passée : +1,5 pts
Palmarès : +0,5 pts
Moyens : -0,7 pts
Staff technique : +0,3 pts
Marge accordée par le conseil : -4,5 pts
Souhaité, non évalué : 15 victoires en championnat
Satisfaction du conseil : 23%
Budget salaires dépassé
```

### offCourse / cs
- Alerts: Vedení vás varovalo. Nyní ho znepokojují vaše výsledky a finance klubu | Platový rozpočet je na 104 %
- Status: "Vedení vás varovalo."

```
CÍLE VEDENÍ
Cíl: 5. místo nebo lepší, nebo bodů: 53
Skotsko lize
Nyní 16. z 20 · bodů: 18, odehráno: 19 · zbývá: 19
Mimo plán
Bodů: 18 z hodnocených zápasů (počet: 19). V plánu od 27 b.; vedení čekalo 28,6.
Vedení viní vaše výsledky a finance klubu.
Proč to vedení očekává
Kádr podle hodnocení klubu na 6. místě z 20: 55,9 b.
Forma minulé sezóny: +1,5 b.
Trofeje: +0,5 b.
Prostředky: -0,7 b.
Realizační tým: +0,3 b.
Rezerva, kterou vedení připouští: -4,5 b.
Žádoucí, nehodnotí se — ligových výher: 15
Spokojenost vedení: 23 %
Mzdový rozpočet překročen
```

### offCourse / tr
- Alerts: Yönetim sizi uyardı. Şu anki endişesi: sonuçlarınız ve kulübün mali durumu | Maaş yükü bütçenin %104'i seviyesinde
- Status: "Yönetim sizi uyardı."

```
YÖNETIM HEDEFLERI
Hedef: 5. sıra veya daha iyisi ya da 53 puan
İskoçya Ligi
Şu an 20 takım içinde 16. · 19 maçta 18 puan · 19 maç kaldı
Hedefin gerisinde
Değerlendirilen 19 maçta 18 puan. 27 puandan itibaren hedef doğrultusunda; yönetim 28,6 bekliyordu.
Yönetim sonuçlarınızı ve kulübün mali durumunu sorumlu tutuyor.
Yönetim bunu neden bekliyor
Kadro, kulüp OVR'sine göre 20 takım içinde 6. sırada: 55,9 puan değerinde
Geçen sezonun formu: +1,5 puan
Kupalar: +0,5 puan
Kaynaklar: -0,7 puan
Teknik ekip: +0,3 puan
Yönetimin tanıdığı pay: -4,5 puan
İstenen, değerlendirilmez: 15 lig galibiyeti
Yönetim memnuniyeti: %23
Maaş bütçesi aşıldı
```

### offCourse / zh-CN
- Alerts: 董事会已向你发出警告。目前令其担忧的是你的战绩和俱乐部的财务 | 工资支出已达预算的 104%
- Status: "董事会已向你发出警告。"

```
董事会目标
目标：第5名或更好，或拿到 53 分
苏格兰联赛
目前 20 队中排第16 · 19 场得 18 分 · 还剩 19 场
进度落后
评判过的 19 场比赛得 18 分。达到 27 分即为达标；董事会预期 28.6 分。
董事会归咎于你的战绩和俱乐部的财务。
董事会为何有此期望
按俱乐部综合，阵容在 20 队中排第 6：价值 55.9 分
上赛季状态：+1.5 分
荣誉：+0.5 分
资源：-0.7 分
教练组：+0.3 分
董事会允许的余量：-4.5 分
期望但不考核：15 场联赛胜利
董事会满意度：23%
薪资预算已超支
```

### targetUnavailable / en
- Alerts: The board has warned you. What concerns it now: your results and the club's finances | Wage bill at 104% of budget
- Status: "The board has warned you."

```
BOARD OBJECTIVES
The current target can't be shown right now.
The board blames your results and the club's finances.
Board satisfaction: 23%
Wage budget overspent
```

### targetUnavailable / de
- Alerts: Der Vorstand hat dich verwarnt. Sorge bereiten ihm jetzt deine Ergebnisse und die Vereinsfinanzen | Lohnkosten bei 104% des Budgets
- Status: "Der Vorstand hat dich verwarnt."

```
VORSTANDSZIELE
Das aktuelle Ziel kann gerade nicht angezeigt werden.
Der Vorstand macht deine Ergebnisse und die Finanzen des Vereins verantwortlich.
Zufriedenheit des Vorstands: 23%
Gehaltsbudget überschritten
```

### targetUnavailable / ru
- Alerts: Совет вынес вам предупреждение. Сейчас его беспокоят ваши результаты и финансы клуба | Фонд зарплат съедает 104% бюджета
- Status: "Совет директоров вынес вам предупреждение."

```
ЦЕЛИ СОВЕТА ДИРЕКТОРОВ
Текущую цель сейчас нельзя показать.
Совет винит ваши результаты и финансы клуба.
Удовлетворённость совета: 23%
Бюджет зарплат превышен
```

### targetUnavailable / fr
- Alerts: Avertissement du conseil. Ce qui l'inquiète à présent : vos résultats et la situation financière du club | Masse salariale à 104% du budget
- Status: "La direction vous a adressé un avertissement."

```
OBJECTIFS DU CONSEIL
L'objectif actuel ne peut pas être affiché pour le moment.
Le conseil met en cause vos résultats et les finances du club.
Satisfaction du conseil : 23%
Budget salaires dépassé
```
