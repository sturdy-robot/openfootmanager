Cloud run board-10b-r8-ui-30dec: DONE

Head verified: `763ea0aefbb301662d3ba896123b69a72a504407` (wip/1512-board-r8-ui). Result branch starts at `ae5e94e`, the commit the session started on. Screenshots are in `shots/`.

**Setup: worked.** apt install exit 0; `npm ci` exit 0; Rust 1.95.0 auto-installed; node v22.24.0.

## A. Gates (no failures; no file needed re-running alone)

| Command | Exit | Result |
|---|---|---|
| `npm run fixture:pages` | 0 | 218s; wrote fixture.generated.ts (676 KB) |
| `npm run format:check` | 0 | 1s; Checked 1278 files, no fixes applied |
| `npm run lint` | 0 | 1s; Checked 1280 files; 161 infos |
| `npm run knip` | 0 | 3s; 2 configuration hints (tailwindcss, .css) |
| `npm run build` | 0 | 28s wall (vite step: built in 1.06s) |
| `npm exec --no -- vitest run src/i18n` | 0 | 13s wall; Test Files 14 passed (14); Tests 101 passed (101) |
| `npm test` | 0 | Test Files 542 passed (542); Tests 6015 passed (6015); 363.23s |

## B. Deliberate fault (caught)

The expression matched once; replaced with `view.competition_name`. `vitest run src/components/home/HomeBoardCard.test.tsx` exit 1: Tests 1 failed | 19 passed (20). Failing: `HomeBoardCard > names the target's league in the player's language` ("Unable to find an element with the text: Scotland League"). Restored with `git checkout`; tree clean.

## C. Screenshots (10 of 10, 960x640, scale 1, element shot of #home-board-card)

Every card had exactly one button, which was clicked. Every shot: `unanswered` = [], `pastEdge()` = [], console errors = none.

## Observations (translation templates, not changed)

- cs reads "Skotsko lize": `tournaments.competitions.league` is "{{country}} lize" in cs.json; "lize" is not the nominative "liga".
- fr reads "Championnat de Écosse" (no elision; French would be "d'Écosse").

Neither string is part of this commit's diff; the card now shows the existing template.

## Card text per shot

### offCourse-de-960x640.png
unanswered []; pastEdge []; console errors []

```
VORSTANDSZIELE
Ziel: 5. Platz oder besser, oder 52 Punkte
Schottland Liga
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

### finalWarning-de-960x640.png
unanswered []; pastEdge []; console errors []

```
VORSTANDSZIELE
Ziel: 5. Platz oder besser, oder 52 Punkte
Schottland Liga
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

### takeover-de-960x640.png
unanswered []; pastEdge []; console errors []

```
VORSTANDSZIELE
Ziel: 21 Punkte aus den 18 Spielen, die bei deiner Übernahme noch übrig waren
Schottland Liga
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

### offCourse-ru-960x640.png
unanswered []; pastEdge []; console errors []

```
ЦЕЛИ СОВЕТА ДИРЕКТОРОВ
Цель: 5-е место или выше, либо очков: 52
Шотландия Лига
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

### finalWarning-ru-960x640.png
unanswered []; pastEdge []; console errors []

```
ЦЕЛИ СОВЕТА ДИРЕКТОРОВ
Цель: 5-е место или выше, либо очков: 52
Шотландия Лига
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

### takeover-ru-960x640.png
unanswered []; pastEdge []; console errors []

```
ЦЕЛИ СОВЕТА ДИРЕКТОРОВ
Цель: очков — 21 в матчах, оставшихся на момент вашего прихода (их было 18)
Шотландия Лига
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

### offCourse-fr-960x640.png
unanswered []; pastEdge []; console errors []

```
OBJECTIFS DU CONSEIL
Objectif : 5e place ou mieux, ou 52 points
Championnat de Écosse
Actuellement 11e sur 20 · 22 pts en 19 matchs · 19 à jouer
En retard
22 pts sur 19 matchs jugés. Dans les temps à partir de 26,1 pts ; le conseil en attendait 28,6.
Le conseil met en cause vos résultats et les finances du club.
Pourquoi le conseil attend cela
Effectif classé 6 sur 20 selon l'OVR du club : vaut 54,5 pts
Forme de la saison passée : +1,5 pts
Palmarès : +2 pts
Moyens : -1,5 pts
Staff technique : +1 pts
Marge accordée par le conseil : -5,5 pts
Souhaité, non évalué : 15 victoires en championnat
Satisfaction du conseil : 24%
Budget salaires dépassé
```

### offCourse-zh-CN-960x640.png
unanswered []; pastEdge []; console errors []

```
董事会目标
目标：第5名或更好，或拿到 52 分
苏格兰联赛
目前 20 队中排第11 · 19 场得 22 分 · 还剩 19 场
进度落后
评判过的 19 场比赛得 22 分。达到 26.1 分即为达标；董事会预期 28.6 分。
董事会归咎于你的战绩和俱乐部的财务。
董事会为何有此期望
按俱乐部综合，阵容在 20 队中排第 6：价值 54.5 分
上赛季状态：+1.5 分
荣誉：+2 分
资源：-1.5 分
教练组：+1 分
董事会允许的余量：-5.5 分
期望但不考核：15 场联赛胜利
董事会满意度：24%
薪资预算已超支
```

### offCourse-tr-960x640.png
unanswered []; pastEdge []; console errors []

```
YÖNETIM HEDEFLERI
Hedef: 5. sıra veya daha iyisi ya da 52 puan
İskoçya Ligi
Şu an 20 takım içinde 11. · 19 maçta 22 puan · 19 maç kaldı
Hedefin gerisinde
Değerlendirilen 19 maçta 22 puan. 26,1 puandan itibaren hedef doğrultusunda; yönetim 28,6 bekliyordu.
Yönetim sonuçlarınızı ve kulübün mali durumunu sorumlu tutuyor.
Yönetim bunu neden bekliyor
Kadro, kulüp OVR'sine göre 20 takım içinde 6. sırada: 54,5 puan değerinde
Geçen sezonun formu: +1,5 puan
Kupalar: +2 puan
Kaynaklar: -1,5 puan
Teknik ekip: +1 puan
Yönetimin tanıdığı pay: -5,5 puan
İstenen, değerlendirilmez: 15 lig galibiyeti
Yönetim memnuniyeti: %24
Maaş bütçesi aşıldı
```

### offCourse-cs-960x640.png
unanswered []; pastEdge []; console errors []

```
CÍLE VEDENÍ
Cíl: 5. místo nebo lepší, nebo bodů: 52
Skotsko lize
Nyní 11. z 20 · bodů: 22, odehráno: 19 · zbývá: 19
Mimo plán
Bodů: 22 z hodnocených zápasů (počet: 19). V plánu od 26,1 b.; vedení čekalo 28,6.
Vedení viní vaše výsledky a finance klubu.
Proč to vedení očekává
Kádr podle hodnocení klubu na 6. místě z 20: 54,5 b.
Forma minulé sezóny: +1,5 b.
Trofeje: +2 b.
Prostředky: -1,5 b.
Realizační tým: +1 b.
Rezerva, kterou vedení připouští: -5,5 b.
Žádoucí, nehodnotí se — ligových výher: 15
Spokojenost vedení: 24 %
Mzdový rozpočet překročen
```
