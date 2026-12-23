Cloud run worldgen-1524-tune1-23dec: DONE

4 CPUs, 15Gi RAM. apt, Rust 1.95.0, pip numpy/scipy: OK. BEFORE 5924e1de2, AFTER 56ab32a93 + fix below. npm skipped.

## 2. Clippy
AFTER as given: exit 101, E0308 in `generator/tests/identity.rs:25`. With fix: exit 0. BEFORE needed no change.

```diff
diff --git a/src-tauri/crates/ofm_core/src/generator/tests/identity.rs b/src-tauri/crates/ofm_core/src/generator/tests/identity.rs
index c7016f77a..4a0dc042b 100644
--- a/src-tauri/crates/ofm_core/src/generator/tests/identity.rs
+++ b/src-tauri/crates/ofm_core/src/generator/tests/identity.rs
@@ -22,7 +22,7 @@ fn a_generated_squad_is_given_something_to_do() {
 
     let (team, players, _) = build_club(
         &tdef,
-        &reputations,
+        &ClubStandards::undivided(&reputations),
         country_codes,
         2026,
         &names_def,
```

## 3. Tests (AFTER)
a. `ofm_core`: exit 101; 3910 passed, 1 failed, 10 ignored. `stadium_capacity_world::the_rule_changes_no_field_but_capacity`: "assertion `left == right` failed: a seeded field moved (the digest is the left-hand value). Re-record the constant only when a change meant to move a seeded draw did so (a new draw ahead of these fields, a changed range), from the generator before that change; never to make this pass", left 1812905030515560469, right 6747672831437171120. BEFORE: passes.

b. season-harness: exit 101; 162 passed, 1 failed, 44 ignored. `gate::a_manager_the_board_would_sack_is_reported_when_nothing_holds_them_on`: "a sacked manager must stop the run, not be run through: RunSummary { days: 291, live_days: 0 }". BEFORE: passes.

Both failed again on an AFTER re-run.

c. `generated_concentration`: exit 0, 4 passed, both trees.

BEFORE:
```
OPENING seed 1: fifths (lowest first): [S 0.5% A 5.5% ovr 69.5; S 7.5% A 10.5% ovr 71.4; S 11.3% A 17.2% ovr 72.9; S 23.0% A 24.1% ovr 74.2; S 56.3% A 36.3% ovr 75.9]; free agents S 1.4% A 6.4%; world S 2.34% A 8.95% mean 69.74 wonderkids 0.25%
OPENING seed 2: fifths (lowest first): [S 0.8% A 4.4% ovr 69.3; S 6.3% A 11.3% ovr 71.3; S 12.1% A 15.2% ovr 73.0; S 26.4% A 24.6% ovr 74.5; S 52.3% A 36.9% ovr 76.0]; free agents S 2.1% A 7.6%; world S 2.60% A 9.16% mean 69.79 wonderkids 0.19%
```

AFTER:
```
OPENING seed 1: fifths (lowest first): [S 0.0% A 4.8% ovr 69.3; S 5.0% A 9.4% ovr 71.2; S 9.0% A 16.6% ovr 72.8; S 24.0% A 24.7% ovr 74.2; S 60.6% A 38.1% ovr 76.2]; free agents S 1.4% A 6.4%; world S 2.42% A 8.89% mean 69.73 wonderkids 0.21%
OPENING seed 2: fifths (lowest first): [S 0.8% A 3.8% ovr 69.2; S 3.5% A 10.3% ovr 71.0; S 12.5% A 15.0% ovr 73.0; S 24.3% A 24.3% ovr 74.5; S 56.9% A 38.8% ovr 76.3]; free agents S 2.0% A 7.8%; world S 2.78% A 8.91% mean 69.80 wonderkids 0.21%
```

## 4. Openings, seeds 21-32
Three runs exit 0, 1 passed each, 6240 club rows each. Third used `0.0 * added`; file restored. Report script exit 0.

```
CLUBS before gate AR start of S1 | tables 12 | ovr SD 2.716 (SE 0.095) mean 68.37 | reputation SD 128 mean 530 | cash p10 3.845e+06 p50 4.426e+06 | wages p50 2.569e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before gate ENG start of S1 | tables 24 | ovr SD 2.215 (SE 0.085) mean 70.19 | reputation SD 64 mean 641 | cash p10 4.112e+06 p50 4.732e+06 | wages p50 2.701e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before gate PT start of S1 | tables 12 | ovr SD 2.767 (SE 0.100) mean 68.43 | reputation SD 130 mean 531 | cash p10 3.866e+06 p50 4.416e+06 | wages p50 2.544e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before gate one-division start of S1 | tables 24 | ovr SD 2.741 (SE 0.047) mean 68.40 | reputation SD 129 mean 531 | cash p10 3.860e+06 p50 4.422e+06 | wages p50 2.558e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before gate one-division tier 1 start of S1 | tables 24 | ovr SD 2.741 (SE 0.047) mean 68.40 | reputation SD 129 mean 531 | cash p10 3.860e+06 p50 4.422e+06 | wages p50 2.558e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before gate two-division start of S1 | tables 24 | ovr SD 2.215 (SE 0.085) mean 70.19 | reputation SD 64 mean 641 | cash p10 4.112e+06 p50 4.732e+06 | wages p50 2.701e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before gate two-division tier 1 start of S1 | tables 12 | ovr SD 2.236 (SE 0.114) mean 71.83 | reputation SD 64 mean 749 | cash p10 4.610e+06 p50 5.262e+06 | wages p50 2.871e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before gate two-division tier 2 start of S1 | tables 12 | ovr SD 2.195 (SE 0.117) mean 68.55 | reputation SD 64 mean 532 | cash p10 4.003e+06 p50 4.423e+06 | wages p50 2.560e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped AR start of S1 | tables 12 | ovr SD 2.366 (SE 0.083) mean 69.26 | reputation SD 128 mean 531 | cash p10 4.078e+06 p50 4.516e+06 | wages p50 2.637e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped BE start of S1 | tables 12 | ovr SD 2.611 (SE 0.146) mean 67.84 | reputation SD 129 mean 421 | cash p10 3.856e+06 p50 4.294e+06 | wages p50 2.506e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped BR start of S1 | tables 24 | ovr SD 2.003 (SE 0.071) mean 69.51 | reputation SD 64 mean 531 | cash p10 4.035e+06 p50 4.548e+06 | wages p50 2.654e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped DE start of S1 | tables 24 | ovr SD 2.095 (SE 0.068) mean 70.82 | reputation SD 64 mean 640 | cash p10 4.269e+06 p50 4.848e+06 | wages p50 2.772e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped ENG start of S1 | tables 24 | ovr SD 1.994 (SE 0.076) mean 70.88 | reputation SD 63 mean 640 | cash p10 4.174e+06 p50 4.825e+06 | wages p50 2.776e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped ES start of S1 | tables 24 | ovr SD 2.055 (SE 0.068) mean 70.83 | reputation SD 64 mean 640 | cash p10 4.223e+06 p50 4.790e+06 | wages p50 2.764e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped FR start of S1 | tables 24 | ovr SD 2.108 (SE 0.067) mean 69.33 | reputation SD 64 mean 530 | cash p10 4.057e+06 p50 4.507e+06 | wages p50 2.635e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped HR start of S1 | tables 12 | ovr SD 2.432 (SE 0.110) mean 67.79 | reputation SD 126 mean 421 | cash p10 3.798e+06 p50 4.303e+06 | wages p50 2.536e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped IE start of S1 | tables 12 | ovr SD 2.351 (SE 0.080) mean 66.45 | reputation SD 121 mean 321 | cash p10 3.665e+06 p50 4.063e+06 | wages p50 2.397e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped IT start of S1 | tables 24 | ovr SD 1.923 (SE 0.053) mean 70.97 | reputation SD 62 mean 642 | cash p10 4.282e+06 p50 4.823e+06 | wages p50 2.775e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped NIR start of S1 | tables 12 | ovr SD 2.338 (SE 0.096) mean 66.48 | reputation SD 123 mean 319 | cash p10 3.623e+06 p50 4.069e+06 | wages p50 2.397e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped NL start of S1 | tables 12 | ovr SD 2.673 (SE 0.075) mean 69.33 | reputation SD 129 mean 530 | cash p10 4.097e+06 p50 4.630e+06 | wages p50 2.685e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped PT start of S1 | tables 12 | ovr SD 2.539 (SE 0.096) mean 69.60 | reputation SD 128 mean 530 | cash p10 3.924e+06 p50 4.532e+06 | wages p50 2.644e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped SCO start of S1 | tables 12 | ovr SD 2.410 (SE 0.110) mean 68.00 | reputation SD 129 mean 421 | cash p10 3.800e+06 p50 4.269e+06 | wages p50 2.510e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped SE start of S1 | tables 12 | ovr SD 2.355 (SE 0.102) mean 67.93 | reputation SD 129 mean 419 | cash p10 3.827e+06 p50 4.275e+06 | wages p50 2.502e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped WAL start of S1 | tables 12 | ovr SD 2.423 (SE 0.144) mean 66.73 | reputation SD 123 mean 321 | cash p10 3.672e+06 p50 4.150e+06 | wages p50 2.437e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped one-division start of S1 | tables 120 | ovr SD 2.452 (SE 0.033) mean 67.94 | reputation SD 126 mean 424 | cash p10 3.781e+06 p50 4.300e+06 | wages p50 2.522e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped one-division tier 1 start of S1 | tables 120 | ovr SD 2.452 (SE 0.033) mean 67.94 | reputation SD 126 mean 424 | cash p10 3.781e+06 p50 4.300e+06 | wages p50 2.522e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped two-division start of S1 | tables 144 | ovr SD 2.031 (SE 0.021) mean 70.39 | reputation SD 63 mean 604 | cash p10 4.153e+06 p50 4.725e+06 | wages p50 2.727e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped two-division tier 1 start of S1 | tables 72 | ovr SD 2.013 (SE 0.039) mean 71.80 | reputation SD 63 mean 712 | cash p10 4.500e+06 p50 5.076e+06 | wages p50 2.846e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped two-division tier 2 start of S1 | tables 72 | ovr SD 2.048 (SE 0.029) mean 68.98 | reputation SD 64 mean 496 | cash p10 4.032e+06 p50 4.461e+06 | wages p50 2.617e+05 | squad p10 23 p50 23 | unrated 0
OVERLAP before gate start of S1 | second-division clubs above the first's median: mean 1.25 max 4
OVERLAP before shipped start of S1 | second-division clubs above the first's median: mean 1.61 max 5
WORLD before gate start of S1 | worlds 12 | s 0.0157 [0.0129-0.0197] a 0.0631 [0.0563-0.0692] mean 69.1066 [68.9880-69.2300] wonderkids 0.0014 [0.0005-0.0022] top_fifth_s 0.5246 [0.4359-0.6571] bottom_fifth_s 0.0103 [0.0000-0.0294] free_agents_s 0.0489 [0.0000-0.1111] free_agents_a 0.1767 [0.1463-0.2229]
WORLD before shipped start of S1 | worlds 12 | s 0.0226 [0.0208-0.0250] a 0.0901 [0.0855-0.0970] mean 69.7149 [69.6250-69.8260] wonderkids 0.0023 [0.0017-0.0028] top_fifth_s 0.5438 [0.4953-0.6010] bottom_fifth_s 0.0175 [0.0000-0.0345] free_agents_s 0.0138 [0.0046-0.0300] free_agents_a 0.0646 [0.0339-0.0778]

CLUBS after gate AR start of S1 | tables 12 | ovr SD 2.716 (SE 0.095) mean 68.37 | reputation SD 128 mean 530 | cash p10 3.845e+06 p50 4.426e+06 | wages p50 2.569e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after gate ENG start of S1 | tables 24 | ovr SD 2.764 (SE 0.099) mean 70.12 | reputation SD 64 mean 641 | cash p10 4.002e+06 p50 4.739e+06 | wages p50 2.708e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after gate PT start of S1 | tables 12 | ovr SD 2.767 (SE 0.100) mean 68.43 | reputation SD 130 mean 531 | cash p10 3.866e+06 p50 4.416e+06 | wages p50 2.544e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after gate one-division start of S1 | tables 24 | ovr SD 2.741 (SE 0.047) mean 68.40 | reputation SD 129 mean 531 | cash p10 3.860e+06 p50 4.422e+06 | wages p50 2.558e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after gate one-division tier 1 start of S1 | tables 24 | ovr SD 2.741 (SE 0.047) mean 68.40 | reputation SD 129 mean 531 | cash p10 3.860e+06 p50 4.422e+06 | wages p50 2.558e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after gate two-division start of S1 | tables 24 | ovr SD 2.764 (SE 0.099) mean 70.12 | reputation SD 64 mean 641 | cash p10 4.002e+06 p50 4.739e+06 | wages p50 2.708e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after gate two-division tier 1 start of S1 | tables 12 | ovr SD 2.722 (SE 0.113) mean 71.87 | reputation SD 64 mean 749 | cash p10 4.535e+06 p50 5.318e+06 | wages p50 2.869e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after gate two-division tier 2 start of S1 | tables 12 | ovr SD 2.806 (SE 0.130) mean 68.38 | reputation SD 64 mean 532 | cash p10 3.849e+06 p50 4.404e+06 | wages p50 2.565e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped AR start of S1 | tables 12 | ovr SD 2.366 (SE 0.083) mean 69.26 | reputation SD 128 mean 531 | cash p10 4.078e+06 p50 4.516e+06 | wages p50 2.637e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped BE start of S1 | tables 12 | ovr SD 2.611 (SE 0.146) mean 67.84 | reputation SD 129 mean 421 | cash p10 3.856e+06 p50 4.294e+06 | wages p50 2.506e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped BR start of S1 | tables 24 | ovr SD 2.311 (SE 0.078) mean 69.49 | reputation SD 64 mean 531 | cash p10 3.973e+06 p50 4.559e+06 | wages p50 2.662e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped DE start of S1 | tables 24 | ovr SD 2.392 (SE 0.076) mean 70.81 | reputation SD 64 mean 640 | cash p10 4.202e+06 p50 4.840e+06 | wages p50 2.780e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped ENG start of S1 | tables 24 | ovr SD 2.323 (SE 0.094) mean 70.89 | reputation SD 63 mean 640 | cash p10 4.113e+06 p50 4.844e+06 | wages p50 2.775e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped ES start of S1 | tables 24 | ovr SD 2.450 (SE 0.070) mean 70.80 | reputation SD 64 mean 640 | cash p10 4.164e+06 p50 4.794e+06 | wages p50 2.762e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped FR start of S1 | tables 24 | ovr SD 2.482 (SE 0.062) mean 69.32 | reputation SD 64 mean 530 | cash p10 3.997e+06 p50 4.554e+06 | wages p50 2.650e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped HR start of S1 | tables 12 | ovr SD 2.432 (SE 0.110) mean 67.79 | reputation SD 126 mean 421 | cash p10 3.798e+06 p50 4.303e+06 | wages p50 2.536e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped IE start of S1 | tables 12 | ovr SD 2.351 (SE 0.080) mean 66.45 | reputation SD 121 mean 321 | cash p10 3.665e+06 p50 4.063e+06 | wages p50 2.397e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped IT start of S1 | tables 24 | ovr SD 2.355 (SE 0.037) mean 70.95 | reputation SD 62 mean 642 | cash p10 4.243e+06 p50 4.837e+06 | wages p50 2.775e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped NIR start of S1 | tables 12 | ovr SD 2.338 (SE 0.096) mean 66.48 | reputation SD 123 mean 319 | cash p10 3.623e+06 p50 4.069e+06 | wages p50 2.397e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped NL start of S1 | tables 12 | ovr SD 2.673 (SE 0.075) mean 69.33 | reputation SD 129 mean 530 | cash p10 4.097e+06 p50 4.630e+06 | wages p50 2.685e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped PT start of S1 | tables 12 | ovr SD 2.539 (SE 0.096) mean 69.60 | reputation SD 128 mean 530 | cash p10 3.924e+06 p50 4.532e+06 | wages p50 2.644e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped SCO start of S1 | tables 12 | ovr SD 2.410 (SE 0.110) mean 68.00 | reputation SD 129 mean 421 | cash p10 3.800e+06 p50 4.269e+06 | wages p50 2.510e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped SE start of S1 | tables 12 | ovr SD 2.355 (SE 0.102) mean 67.93 | reputation SD 129 mean 419 | cash p10 3.827e+06 p50 4.275e+06 | wages p50 2.502e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped WAL start of S1 | tables 12 | ovr SD 2.423 (SE 0.144) mean 66.73 | reputation SD 123 mean 321 | cash p10 3.672e+06 p50 4.150e+06 | wages p50 2.437e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped one-division start of S1 | tables 120 | ovr SD 2.452 (SE 0.033) mean 67.94 | reputation SD 126 mean 424 | cash p10 3.781e+06 p50 4.300e+06 | wages p50 2.522e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped one-division tier 1 start of S1 | tables 120 | ovr SD 2.452 (SE 0.033) mean 67.94 | reputation SD 126 mean 424 | cash p10 3.781e+06 p50 4.300e+06 | wages p50 2.522e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped two-division start of S1 | tables 144 | ovr SD 2.386 (SE 0.021) mean 70.38 | reputation SD 63 mean 604 | cash p10 4.094e+06 p50 4.730e+06 | wages p50 2.727e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped two-division tier 1 start of S1 | tables 72 | ovr SD 2.367 (SE 0.047) mean 71.86 | reputation SD 63 mean 712 | cash p10 4.460e+06 p50 5.095e+06 | wages p50 2.849e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped two-division tier 2 start of S1 | tables 72 | ovr SD 2.406 (SE 0.029) mean 68.89 | reputation SD 64 mean 496 | cash p10 3.955e+06 p50 4.454e+06 | wages p50 2.609e+05 | squad p10 23 p50 23 | unrated 0
OVERLAP after gate start of S1 | second-division clubs above the first's median: mean 1.92 max 6
OVERLAP after shipped start of S1 | second-division clubs above the first's median: mean 2.07 max 6
WORLD after gate start of S1 | worlds 12 | s 0.0165 [0.0121-0.0209] a 0.0627 [0.0559-0.0693] mean 69.0993 [68.9840-69.2380] wonderkids 0.0012 [0.0003-0.0017] top_fifth_s 0.5693 [0.5122-0.6383] bottom_fifth_s 0.0084 [0.0000-0.0312] free_agents_s 0.0464 [0.0000-0.0870] free_agents_a 0.1774 [0.1508-0.2164]
WORLD after shipped start of S1 | worlds 12 | s 0.0228 [0.0200-0.0252] a 0.0905 [0.0867-0.0947] mean 69.7137 [69.6190-69.8330] wonderkids 0.0023 [0.0017-0.0028] top_fifth_s 0.5849 [0.5318-0.6881] bottom_fifth_s 0.0157 [0.0000-0.0333] free_agents_s 0.0137 [0.0045-0.0297] free_agents_a 0.0642 [0.0346-0.0751]

CLUBS noabsorb gate AR start of S1 | tables 12 | ovr SD 2.716 (SE 0.095) mean 68.37 | reputation SD 128 mean 530 | cash p10 3.845e+06 p50 4.426e+06 | wages p50 2.569e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb gate ENG start of S1 | tables 24 | ovr SD 2.775 (SE 0.100) mean 70.16 | reputation SD 64 mean 641 | cash p10 4.005e+06 p50 4.735e+06 | wages p50 2.713e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb gate PT start of S1 | tables 12 | ovr SD 2.767 (SE 0.100) mean 68.43 | reputation SD 130 mean 531 | cash p10 3.866e+06 p50 4.416e+06 | wages p50 2.544e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb gate one-division start of S1 | tables 24 | ovr SD 2.741 (SE 0.047) mean 68.40 | reputation SD 129 mean 531 | cash p10 3.860e+06 p50 4.422e+06 | wages p50 2.558e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb gate one-division tier 1 start of S1 | tables 24 | ovr SD 2.741 (SE 0.047) mean 68.40 | reputation SD 129 mean 531 | cash p10 3.860e+06 p50 4.422e+06 | wages p50 2.558e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb gate two-division start of S1 | tables 24 | ovr SD 2.775 (SE 0.100) mean 70.16 | reputation SD 64 mean 641 | cash p10 4.005e+06 p50 4.735e+06 | wages p50 2.713e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb gate two-division tier 1 start of S1 | tables 12 | ovr SD 2.771 (SE 0.121) mean 71.87 | reputation SD 64 mean 749 | cash p10 4.545e+06 p50 5.309e+06 | wages p50 2.858e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb gate two-division tier 2 start of S1 | tables 12 | ovr SD 2.778 (SE 0.138) mean 68.45 | reputation SD 64 mean 532 | cash p10 3.849e+06 p50 4.417e+06 | wages p50 2.567e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped AR start of S1 | tables 12 | ovr SD 2.366 (SE 0.083) mean 69.26 | reputation SD 128 mean 531 | cash p10 4.078e+06 p50 4.516e+06 | wages p50 2.637e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped BE start of S1 | tables 12 | ovr SD 2.611 (SE 0.146) mean 67.84 | reputation SD 129 mean 421 | cash p10 3.856e+06 p50 4.294e+06 | wages p50 2.506e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped BR start of S1 | tables 24 | ovr SD 2.333 (SE 0.077) mean 69.52 | reputation SD 64 mean 531 | cash p10 3.968e+06 p50 4.565e+06 | wages p50 2.665e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped DE start of S1 | tables 24 | ovr SD 2.427 (SE 0.072) mean 70.82 | reputation SD 64 mean 640 | cash p10 4.187e+06 p50 4.839e+06 | wages p50 2.774e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped ENG start of S1 | tables 24 | ovr SD 2.397 (SE 0.087) mean 70.90 | reputation SD 63 mean 640 | cash p10 4.113e+06 p50 4.841e+06 | wages p50 2.777e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped ES start of S1 | tables 24 | ovr SD 2.475 (SE 0.074) mean 70.84 | reputation SD 64 mean 640 | cash p10 4.166e+06 p50 4.802e+06 | wages p50 2.768e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped FR start of S1 | tables 24 | ovr SD 2.523 (SE 0.065) mean 69.34 | reputation SD 64 mean 530 | cash p10 3.999e+06 p50 4.561e+06 | wages p50 2.647e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped HR start of S1 | tables 12 | ovr SD 2.432 (SE 0.110) mean 67.79 | reputation SD 126 mean 421 | cash p10 3.798e+06 p50 4.303e+06 | wages p50 2.536e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped IE start of S1 | tables 12 | ovr SD 2.351 (SE 0.080) mean 66.45 | reputation SD 121 mean 321 | cash p10 3.665e+06 p50 4.063e+06 | wages p50 2.397e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped IT start of S1 | tables 24 | ovr SD 2.364 (SE 0.042) mean 70.98 | reputation SD 62 mean 642 | cash p10 4.242e+06 p50 4.841e+06 | wages p50 2.771e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped NIR start of S1 | tables 12 | ovr SD 2.338 (SE 0.096) mean 66.48 | reputation SD 123 mean 319 | cash p10 3.623e+06 p50 4.069e+06 | wages p50 2.397e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped NL start of S1 | tables 12 | ovr SD 2.673 (SE 0.075) mean 69.33 | reputation SD 129 mean 530 | cash p10 4.097e+06 p50 4.630e+06 | wages p50 2.685e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped PT start of S1 | tables 12 | ovr SD 2.539 (SE 0.096) mean 69.60 | reputation SD 128 mean 530 | cash p10 3.924e+06 p50 4.532e+06 | wages p50 2.644e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped SCO start of S1 | tables 12 | ovr SD 2.410 (SE 0.110) mean 68.00 | reputation SD 129 mean 421 | cash p10 3.800e+06 p50 4.269e+06 | wages p50 2.510e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped SE start of S1 | tables 12 | ovr SD 2.355 (SE 0.102) mean 67.93 | reputation SD 129 mean 419 | cash p10 3.827e+06 p50 4.275e+06 | wages p50 2.502e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped WAL start of S1 | tables 12 | ovr SD 2.423 (SE 0.144) mean 66.73 | reputation SD 123 mean 321 | cash p10 3.672e+06 p50 4.150e+06 | wages p50 2.437e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped one-division start of S1 | tables 120 | ovr SD 2.452 (SE 0.033) mean 67.94 | reputation SD 126 mean 424 | cash p10 3.781e+06 p50 4.300e+06 | wages p50 2.522e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped one-division tier 1 start of S1 | tables 120 | ovr SD 2.452 (SE 0.033) mean 67.94 | reputation SD 126 mean 424 | cash p10 3.781e+06 p50 4.300e+06 | wages p50 2.522e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped two-division start of S1 | tables 144 | ovr SD 2.420 (SE 0.019) mean 70.40 | reputation SD 63 mean 604 | cash p10 4.088e+06 p50 4.730e+06 | wages p50 2.729e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped two-division tier 1 start of S1 | tables 72 | ovr SD 2.410 (SE 0.044) mean 71.88 | reputation SD 63 mean 712 | cash p10 4.466e+06 p50 5.100e+06 | wages p50 2.851e+05 | squad p10 23 p50 23 | unrated 0
CLUBS noabsorb shipped two-division tier 2 start of S1 | tables 72 | ovr SD 2.431 (SE 0.029) mean 68.92 | reputation SD 64 mean 496 | cash p10 3.960e+06 p50 4.455e+06 | wages p50 2.610e+05 | squad p10 23 p50 23 | unrated 0
OVERLAP noabsorb gate start of S1 | second-division clubs above the first's median: mean 2.17 max 6
OVERLAP noabsorb shipped start of S1 | second-division clubs above the first's median: mean 2.17 max 6
WORLD noabsorb gate start of S1 | worlds 12 | s 0.0179 [0.0129-0.0237] a 0.0636 [0.0559-0.0700] mean 69.1017 [68.9860-69.2310] wonderkids 0.0019 [0.0008-0.0028] top_fifth_s 0.5612 [0.5000-0.6341] bottom_fifth_s 0.0097 [0.0000-0.0294] free_agents_s 0.0429 [0.0000-0.0833] free_agents_a 0.1752 [0.1420-0.2079]
WORLD noabsorb shipped start of S1 | worlds 12 | s 0.0249 [0.0221-0.0275] a 0.0916 [0.0867-0.0970] mean 69.7142 [69.6170-69.8340] wonderkids 0.0030 [0.0024-0.0035] top_fifth_s 0.5875 [0.5336-0.6667] bottom_fifth_s 0.0144 [0.0000-0.0307] free_agents_s 0.0126 [0.0042-0.0276] free_agents_a 0.0635 [0.0339-0.0733]

```

## 5. One-division unmoved?
Yes. One-division nations (seed, nation with only tier 1): 2880 rows before, 2880 after; 2880 identical on all nine fields, 0 differ, so no ovr difference. (gate 480, shipped 2400 rows.)

Two-division nations, reputation, cash and squad only: 3360 rows (gate 480, shipped 2880); 864 identical, 2496 differ. Per column differing: reputation 0, cash 2496, squad 0. Largest ovr difference among the differing rows: 4.3326999999999884. (Outside the question: ovr differs in 3300 of 3360 rows, wages in 3359.)

## 6. Ten seasons
All exit 0; no seed or season dropped.
```
start gate before 2026-12-23T15:35:00Z
end gate before exit=0 wall=733s 2026-12-23T15:47:13Z
start gate after 2026-12-23T15:47:13Z
end gate after exit=0 wall=696s 2026-12-23T15:58:49Z
start shipped before 2026-12-23T15:58:49Z
end shipped before exit=0 wall=2097s 2026-12-23T16:33:46Z
start shipped after 2026-12-23T16:33:46Z
end shipped after exit=0 wall=2018s 2026-12-23T17:07:24Z
ALLDONE
gate-before: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 732.83s
gate-after: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 695.71s
shipped-before: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 2096.63s
shipped-after: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 2017.99s
```

### gate report
```
CLUBS before gate AR start of S1 | tables 12 | ovr SD 2.716 (SE 0.095) mean 68.37 | reputation SD 128 mean 530 | cash p10 3.845e+06 p50 4.426e+06 | wages p50 2.569e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before gate ENG start of S1 | tables 24 | ovr SD 2.215 (SE 0.085) mean 70.19 | reputation SD 64 mean 641 | cash p10 4.112e+06 p50 4.732e+06 | wages p50 2.701e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before gate PT start of S1 | tables 12 | ovr SD 2.767 (SE 0.100) mean 68.43 | reputation SD 130 mean 531 | cash p10 3.866e+06 p50 4.416e+06 | wages p50 2.544e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before gate one-division start of S1 | tables 24 | ovr SD 2.741 (SE 0.047) mean 68.40 | reputation SD 129 mean 531 | cash p10 3.860e+06 p50 4.422e+06 | wages p50 2.558e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before gate one-division start of S2 | tables 24 | ovr SD 2.627 (SE 0.053) mean 68.22 | reputation SD 143 mean 531 | cash p10 8.427e+06 p50 1.464e+07 | wages p50 2.792e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before gate one-division start of S5 | tables 24 | ovr SD 2.596 (SE 0.088) mean 68.09 | reputation SD 169 mean 531 | cash p10 1.519e+07 p50 4.582e+07 | wages p50 3.219e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before gate one-division start of S6 | tables 24 | ovr SD 2.504 (SE 0.077) mean 68.35 | reputation SD 176 mean 532 | cash p10 1.508e+07 p50 5.251e+07 | wages p50 3.493e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before gate one-division start of S10 | tables 24 | ovr SD 2.487 (SE 0.051) mean 68.78 | reputation SD 201 mean 532 | cash p10 2.804e+06 p50 7.526e+07 | wages p50 3.765e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before gate one-division start of S11 | tables 24 | ovr SD 2.399 (SE 0.052) mean 68.85 | reputation SD 207 mean 533 | cash p10 -1.612e+06 p50 8.128e+07 | wages p50 3.790e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before gate one-division tier 1 start of S1 | tables 24 | ovr SD 2.741 (SE 0.047) mean 68.40 | reputation SD 129 mean 531 | cash p10 3.860e+06 p50 4.422e+06 | wages p50 2.558e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before gate one-division tier 1 start of S2 | tables 24 | ovr SD 2.627 (SE 0.053) mean 68.22 | reputation SD 143 mean 531 | cash p10 8.427e+06 p50 1.464e+07 | wages p50 2.792e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before gate one-division tier 1 start of S5 | tables 24 | ovr SD 2.596 (SE 0.088) mean 68.09 | reputation SD 169 mean 531 | cash p10 1.519e+07 p50 4.582e+07 | wages p50 3.219e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before gate one-division tier 1 start of S6 | tables 24 | ovr SD 2.504 (SE 0.077) mean 68.35 | reputation SD 176 mean 532 | cash p10 1.508e+07 p50 5.251e+07 | wages p50 3.493e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before gate one-division tier 1 start of S10 | tables 24 | ovr SD 2.487 (SE 0.051) mean 68.78 | reputation SD 201 mean 532 | cash p10 2.804e+06 p50 7.526e+07 | wages p50 3.765e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before gate one-division tier 1 start of S11 | tables 24 | ovr SD 2.399 (SE 0.052) mean 68.85 | reputation SD 207 mean 533 | cash p10 -1.612e+06 p50 8.128e+07 | wages p50 3.790e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before gate two-division start of S1 | tables 24 | ovr SD 2.215 (SE 0.085) mean 70.19 | reputation SD 64 mean 641 | cash p10 4.112e+06 p50 4.732e+06 | wages p50 2.701e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before gate two-division start of S2 | tables 24 | ovr SD 2.152 (SE 0.062) mean 70.11 | reputation SD 90 mean 641 | cash p10 9.584e+06 p50 1.484e+07 | wages p50 2.948e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before gate two-division start of S5 | tables 24 | ovr SD 2.318 (SE 0.042) mean 70.40 | reputation SD 115 mean 641 | cash p10 1.696e+07 p50 2.826e+07 | wages p50 3.603e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before gate two-division start of S6 | tables 24 | ovr SD 2.222 (SE 0.081) mean 70.54 | reputation SD 119 mean 640 | cash p10 1.752e+07 p50 3.042e+07 | wages p50 3.872e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before gate two-division start of S10 | tables 24 | ovr SD 2.329 (SE 0.048) mean 70.55 | reputation SD 131 mean 637 | cash p10 1.006e+07 p50 3.395e+07 | wages p50 4.023e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before gate two-division start of S11 | tables 24 | ovr SD 2.355 (SE 0.044) mean 70.58 | reputation SD 140 mean 636 | cash p10 7.105e+06 p50 3.365e+07 | wages p50 3.995e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before gate two-division tier 1 start of S1 | tables 12 | ovr SD 2.236 (SE 0.114) mean 71.83 | reputation SD 64 mean 749 | cash p10 4.610e+06 p50 5.262e+06 | wages p50 2.871e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before gate two-division tier 1 start of S2 | tables 12 | ovr SD 2.137 (SE 0.076) mean 71.72 | reputation SD 92 mean 750 | cash p10 1.276e+07 p50 1.720e+07 | wages p50 3.101e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before gate two-division tier 1 start of S5 | tables 12 | ovr SD 2.401 (SE 0.074) mean 71.63 | reputation SD 115 mean 765 | cash p10 1.936e+07 p50 3.096e+07 | wages p50 3.916e+05 | squad p10 24 p50 27 | unrated 0
CLUBS before gate two-division tier 1 start of S6 | tables 12 | ovr SD 2.377 (SE 0.117) mean 71.90 | reputation SD 117 mean 769 | cash p10 2.175e+07 p50 3.249e+07 | wages p50 4.229e+05 | squad p10 25 p50 27 | unrated 0
CLUBS before gate two-division tier 1 start of S10 | tables 12 | ovr SD 2.212 (SE 0.084) mean 71.93 | reputation SD 123 mean 785 | cash p10 1.657e+07 p50 3.914e+07 | wages p50 4.163e+05 | squad p10 25 p50 26 | unrated 0
CLUBS before gate two-division tier 1 start of S11 | tables 12 | ovr SD 2.138 (SE 0.064) mean 71.88 | reputation SD 130 mean 781 | cash p10 1.158e+07 p50 3.908e+07 | wages p50 4.078e+05 | squad p10 25 p50 26 | unrated 0
CLUBS before gate two-division tier 2 start of S1 | tables 12 | ovr SD 2.195 (SE 0.117) mean 68.55 | reputation SD 64 mean 532 | cash p10 4.003e+06 p50 4.423e+06 | wages p50 2.560e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before gate two-division tier 2 start of S2 | tables 12 | ovr SD 2.166 (SE 0.083) mean 68.51 | reputation SD 87 mean 532 | cash p10 8.702e+06 p50 1.250e+07 | wages p50 2.805e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before gate two-division tier 2 start of S5 | tables 12 | ovr SD 2.233 (SE 0.075) mean 69.16 | reputation SD 114 mean 516 | cash p10 1.482e+07 p50 2.516e+07 | wages p50 3.358e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before gate two-division tier 2 start of S6 | tables 12 | ovr SD 2.055 (SE 0.080) mean 69.17 | reputation SD 121 mean 510 | cash p10 1.537e+07 p50 2.779e+07 | wages p50 3.670e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before gate two-division tier 2 start of S10 | tables 12 | ovr SD 2.440 (SE 0.099) mean 69.18 | reputation SD 138 mean 488 | cash p10 2.613e+06 p50 2.930e+07 | wages p50 3.889e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before gate two-division tier 2 start of S11 | tables 12 | ovr SD 2.554 (SE 0.071) mean 69.28 | reputation SD 149 mean 491 | cash p10 -3.056e+06 p50 2.910e+07 | wages p50 3.907e+05 | squad p10 24 p50 26 | unrated 0
OVERLAP before gate start of S1 | second-division clubs above the first's median: mean 1.25 max 4
OVERLAP before gate start of S2 | second-division clubs above the first's median: mean 1.50 max 5
OVERLAP before gate start of S5 | second-division clubs above the first's median: mean 2.92 max 7
OVERLAP before gate start of S6 | second-division clubs above the first's median: mean 2.00 max 5
OVERLAP before gate start of S10 | second-division clubs above the first's median: mean 2.75 max 5
OVERLAP before gate start of S11 | second-division clubs above the first's median: mean 3.67 max 6
SEASON before gate one-division S1 | tables 24 | slope +0.079 | R2 0.297 | residual var 0.110 | strongest club champion 29.2% (SE 9.3%)
SEASON before gate one-division S10 | tables 24 | slope +0.098 | R2 0.343 | residual var 0.113 | strongest club champion 29.2% (SE 9.3%)
SEASON before gate one-division S2+ | tables 216 | slope +0.106 | R2 0.364 | residual var 0.128 | strongest club champion 23.6% (SE 2.9%)
SEASON before gate one-division S5 | tables 24 | slope +0.103 | R2 0.347 | residual var 0.134 | strongest club champion 29.2% (SE 9.3%)
SEASON before gate one-division tier 1 S1 | tables 24 | slope +0.079 | R2 0.297 | residual var 0.110 | strongest club champion 29.2% (SE 9.3%)
SEASON before gate one-division tier 1 S10 | tables 24 | slope +0.098 | R2 0.343 | residual var 0.113 | strongest club champion 29.2% (SE 9.3%)
SEASON before gate one-division tier 1 S2+ | tables 216 | slope +0.106 | R2 0.364 | residual var 0.128 | strongest club champion 23.6% (SE 2.9%)
SEASON before gate one-division tier 1 S5 | tables 24 | slope +0.103 | R2 0.347 | residual var 0.134 | strongest club champion 29.2% (SE 9.3%)
SEASON before gate two-division S1 | tables 24 | slope +0.098 | R2 0.220 | residual var 0.168 | strongest club champion 25.0% (SE 8.8%)
SEASON before gate two-division S10 | tables 24 | slope +0.072 | R2 0.217 | residual var 0.101 | strongest club champion 8.3% (SE 5.6%)
SEASON before gate two-division S2+ | tables 216 | slope +0.072 | R2 0.170 | residual var 0.132 | strongest club champion 12.5% (SE 2.3%)
SEASON before gate two-division S5 | tables 24 | slope +0.077 | R2 0.192 | residual var 0.134 | strongest club champion 20.8% (SE 8.3%)
SEASON before gate two-division tier 1 S1 | tables 12 | slope +0.116 | R2 0.282 | residual var 0.170 | strongest club champion 25.0% (SE 12.5%)
SEASON before gate two-division tier 1 S10 | tables 12 | slope +0.080 | R2 0.224 | residual var 0.107 | strongest club champion 8.3% (SE 8.0%)
SEASON before gate two-division tier 1 S2+ | tables 108 | slope +0.071 | R2 0.157 | residual var 0.139 | strongest club champion 11.1% (SE 3.0%)
SEASON before gate two-division tier 1 S5 | tables 12 | slope +0.065 | R2 0.138 | residual var 0.152 | strongest club champion 33.3% (SE 13.6%)
SEASON before gate two-division tier 2 S1 | tables 12 | slope +0.080 | R2 0.160 | residual var 0.162 | strongest club champion 25.0% (SE 12.5%)
SEASON before gate two-division tier 2 S10 | tables 12 | slope +0.066 | R2 0.214 | residual var 0.095 | strongest club champion 8.3% (SE 8.0%)
SEASON before gate two-division tier 2 S2+ | tables 108 | slope +0.074 | R2 0.183 | residual var 0.125 | strongest club champion 13.9% (SE 3.3%)
SEASON before gate two-division tier 2 S5 | tables 12 | slope +0.091 | R2 0.265 | residual var 0.115 | strongest club champion 8.3% (SE 8.0%)
WORLD before gate start of S1 | worlds 12 | s 0.0157 [0.0129-0.0197] a 0.0631 [0.0563-0.0692] mean 69.1066 [68.9880-69.2300] wonderkids 0.0014 [0.0005-0.0022] top_fifth_s 0.5246 [0.4359-0.6571] bottom_fifth_s 0.0103 [0.0000-0.0294] free_agents_s 0.0489 [0.0000-0.1111] free_agents_a 0.1767 [0.1463-0.2229]
WORLD before gate start of S2 | worlds 12 | s 0.0119 [0.0099-0.0164] a 0.0529 [0.0475-0.0614] mean 68.6051 [68.4870-68.7320] wonderkids 0.0017 [0.0003-0.0022] top_fifth_s 0.5550 [0.4000-0.6538] bottom_fifth_s 0.0115 [0.0000-0.0400] free_agents_s 0.0356 [0.0000-0.0811] free_agents_a 0.1391 [0.1069-0.1704]
WORLD before gate start of S5 | worlds 12 | s 0.0063 [0.0041-0.0105] a 0.0383 [0.0327-0.0452] mean 67.7987 [67.6930-67.9670] wonderkids 0.0009 [0.0002-0.0020] top_fifth_s 0.4471 [0.2941-0.5714] bottom_fifth_s 0.0214 [0.0000-0.1176] free_agents_s 0.0528 [0.0000-0.1250] free_agents_a 0.1303 [0.0784-0.1667]
WORLD before gate start of S6 | worlds 12 | s 0.0055 [0.0022-0.0097] a 0.0372 [0.0277-0.0422] mean 67.7370 [67.6370-67.9600] wonderkids 0.0010 [0.0005-0.0020] top_fifth_s 0.4507 [0.2000-0.6316] bottom_fifth_s 0.0250 [0.0000-0.0833] free_agents_s 0.0201 [0.0000-0.0714] free_agents_a 0.0815 [0.0179-0.1493]
WORLD before gate start of S10 | worlds 12 | s 0.0044 [0.0026-0.0066] a 0.0349 [0.0302-0.0403] mean 67.5578 [67.4670-67.6500] wonderkids 0.0010 [0.0002-0.0022] top_fifth_s 0.4965 [0.4000-0.8182] bottom_fifth_s 0.0653 [0.0000-0.2000] free_agents_s 0.0083 [0.0000-0.1000] free_agents_a 0.0449 [0.0097-0.0763]
WORLD before gate start of S11 | worlds 12 | s 0.0044 [0.0018-0.0064] a 0.0341 [0.0286-0.0413] mean 67.4803 [67.3160-67.5610] wonderkids 0.0011 [0.0000-0.0023] top_fifth_s 0.4832 [0.3333-0.8333] bottom_fifth_s 0.0417 [0.0000-0.3000] free_agents_s 0.0000 [0.0000-0.0000] free_agents_a 0.0188 [0.0000-0.0492]

CLUBS after gate AR start of S1 | tables 12 | ovr SD 2.716 (SE 0.095) mean 68.37 | reputation SD 128 mean 530 | cash p10 3.845e+06 p50 4.426e+06 | wages p50 2.569e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after gate ENG start of S1 | tables 24 | ovr SD 2.764 (SE 0.099) mean 70.12 | reputation SD 64 mean 641 | cash p10 4.002e+06 p50 4.739e+06 | wages p50 2.708e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after gate PT start of S1 | tables 12 | ovr SD 2.767 (SE 0.100) mean 68.43 | reputation SD 130 mean 531 | cash p10 3.866e+06 p50 4.416e+06 | wages p50 2.544e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after gate one-division start of S1 | tables 24 | ovr SD 2.741 (SE 0.047) mean 68.40 | reputation SD 129 mean 531 | cash p10 3.860e+06 p50 4.422e+06 | wages p50 2.558e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after gate one-division start of S2 | tables 24 | ovr SD 2.629 (SE 0.053) mean 68.21 | reputation SD 143 mean 531 | cash p10 8.620e+06 p50 1.461e+07 | wages p50 2.792e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after gate one-division start of S5 | tables 24 | ovr SD 2.600 (SE 0.069) mean 68.05 | reputation SD 168 mean 531 | cash p10 1.509e+07 p50 4.574e+07 | wages p50 3.197e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after gate one-division start of S6 | tables 24 | ovr SD 2.491 (SE 0.052) mean 68.31 | reputation SD 175 mean 532 | cash p10 1.548e+07 p50 5.001e+07 | wages p50 3.486e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after gate one-division start of S10 | tables 24 | ovr SD 2.463 (SE 0.053) mean 68.83 | reputation SD 200 mean 532 | cash p10 3.845e+06 p50 7.310e+07 | wages p50 3.763e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after gate one-division start of S11 | tables 24 | ovr SD 2.404 (SE 0.036) mean 68.84 | reputation SD 206 mean 533 | cash p10 -1.985e+06 p50 7.760e+07 | wages p50 3.770e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after gate one-division tier 1 start of S1 | tables 24 | ovr SD 2.741 (SE 0.047) mean 68.40 | reputation SD 129 mean 531 | cash p10 3.860e+06 p50 4.422e+06 | wages p50 2.558e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after gate one-division tier 1 start of S2 | tables 24 | ovr SD 2.629 (SE 0.053) mean 68.21 | reputation SD 143 mean 531 | cash p10 8.620e+06 p50 1.461e+07 | wages p50 2.792e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after gate one-division tier 1 start of S5 | tables 24 | ovr SD 2.600 (SE 0.069) mean 68.05 | reputation SD 168 mean 531 | cash p10 1.509e+07 p50 4.574e+07 | wages p50 3.197e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after gate one-division tier 1 start of S6 | tables 24 | ovr SD 2.491 (SE 0.052) mean 68.31 | reputation SD 175 mean 532 | cash p10 1.548e+07 p50 5.001e+07 | wages p50 3.486e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after gate one-division tier 1 start of S10 | tables 24 | ovr SD 2.463 (SE 0.053) mean 68.83 | reputation SD 200 mean 532 | cash p10 3.845e+06 p50 7.310e+07 | wages p50 3.763e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after gate one-division tier 1 start of S11 | tables 24 | ovr SD 2.404 (SE 0.036) mean 68.84 | reputation SD 206 mean 533 | cash p10 -1.985e+06 p50 7.760e+07 | wages p50 3.770e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after gate two-division start of S1 | tables 24 | ovr SD 2.764 (SE 0.099) mean 70.12 | reputation SD 64 mean 641 | cash p10 4.002e+06 p50 4.739e+06 | wages p50 2.708e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after gate two-division start of S2 | tables 24 | ovr SD 2.508 (SE 0.058) mean 70.05 | reputation SD 84 mean 641 | cash p10 9.722e+06 p50 1.498e+07 | wages p50 2.946e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after gate two-division start of S5 | tables 24 | ovr SD 2.449 (SE 0.044) mean 70.26 | reputation SD 115 mean 640 | cash p10 1.733e+07 p50 2.717e+07 | wages p50 3.622e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after gate two-division start of S6 | tables 24 | ovr SD 2.382 (SE 0.068) mean 70.41 | reputation SD 115 mean 640 | cash p10 1.762e+07 p50 2.970e+07 | wages p50 3.870e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after gate two-division start of S10 | tables 24 | ovr SD 2.424 (SE 0.064) mean 70.45 | reputation SD 129 mean 637 | cash p10 1.017e+07 p50 3.409e+07 | wages p50 3.991e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after gate two-division start of S11 | tables 24 | ovr SD 2.404 (SE 0.077) mean 70.48 | reputation SD 136 mean 636 | cash p10 7.409e+06 p50 3.431e+07 | wages p50 4.001e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after gate two-division tier 1 start of S1 | tables 12 | ovr SD 2.722 (SE 0.113) mean 71.87 | reputation SD 64 mean 749 | cash p10 4.535e+06 p50 5.318e+06 | wages p50 2.869e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after gate two-division tier 1 start of S2 | tables 12 | ovr SD 2.415 (SE 0.100) mean 72.00 | reputation SD 86 mean 754 | cash p10 1.304e+07 p50 1.727e+07 | wages p50 3.138e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after gate two-division tier 1 start of S5 | tables 12 | ovr SD 2.396 (SE 0.074) mean 71.90 | reputation SD 113 mean 763 | cash p10 1.982e+07 p50 3.036e+07 | wages p50 3.858e+05 | squad p10 25 p50 27 | unrated 0
CLUBS after gate two-division tier 1 start of S6 | tables 12 | ovr SD 2.394 (SE 0.114) mean 72.02 | reputation SD 112 mean 771 | cash p10 2.077e+07 p50 3.239e+07 | wages p50 4.264e+05 | squad p10 25 p50 27 | unrated 0
CLUBS after gate two-division tier 1 start of S10 | tables 12 | ovr SD 2.319 (SE 0.106) mean 72.09 | reputation SD 122 mean 786 | cash p10 1.909e+07 p50 3.741e+07 | wages p50 4.141e+05 | squad p10 25 p50 26 | unrated 0
CLUBS after gate two-division tier 1 start of S11 | tables 12 | ovr SD 2.288 (SE 0.094) mean 72.05 | reputation SD 127 mean 782 | cash p10 1.637e+07 p50 3.743e+07 | wages p50 4.154e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after gate two-division tier 2 start of S1 | tables 12 | ovr SD 2.806 (SE 0.130) mean 68.38 | reputation SD 64 mean 532 | cash p10 3.849e+06 p50 4.404e+06 | wages p50 2.565e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after gate two-division tier 2 start of S2 | tables 12 | ovr SD 2.597 (SE 0.105) mean 68.11 | reputation SD 82 mean 528 | cash p10 8.799e+06 p50 1.216e+07 | wages p50 2.785e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after gate two-division tier 2 start of S5 | tables 12 | ovr SD 2.500 (SE 0.061) mean 68.62 | reputation SD 117 mean 518 | cash p10 1.536e+07 p50 2.445e+07 | wages p50 3.366e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after gate two-division tier 2 start of S6 | tables 12 | ovr SD 2.369 (SE 0.069) mean 68.81 | reputation SD 118 mean 509 | cash p10 1.486e+07 p50 2.745e+07 | wages p50 3.611e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after gate two-division tier 2 start of S10 | tables 12 | ovr SD 2.525 (SE 0.107) mean 68.81 | reputation SD 136 mean 489 | cash p10 4.653e+06 p50 2.726e+07 | wages p50 3.828e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after gate two-division tier 2 start of S11 | tables 12 | ovr SD 2.514 (SE 0.116) mean 68.92 | reputation SD 144 mean 489 | cash p10 5.095e+05 p50 2.601e+07 | wages p50 3.879e+05 | squad p10 24 p50 26 | unrated 0
OVERLAP after gate start of S1 | second-division clubs above the first's median: mean 1.92 max 6
OVERLAP after gate start of S2 | second-division clubs above the first's median: mean 1.33 max 4
OVERLAP after gate start of S5 | second-division clubs above the first's median: mean 2.17 max 10
OVERLAP after gate start of S6 | second-division clubs above the first's median: mean 2.25 max 5
OVERLAP after gate start of S10 | second-division clubs above the first's median: mean 1.92 max 5
OVERLAP after gate start of S11 | second-division clubs above the first's median: mean 2.00 max 5
SEASON after gate one-division S1 | tables 24 | slope +0.080 | R2 0.310 | residual var 0.108 | strongest club champion 29.2% (SE 9.3%)
SEASON after gate one-division S10 | tables 24 | slope +0.100 | R2 0.334 | residual var 0.120 | strongest club champion 20.8% (SE 8.3%)
SEASON after gate one-division S2+ | tables 216 | slope +0.102 | R2 0.342 | residual var 0.131 | strongest club champion 15.7% (SE 2.5%)
SEASON after gate one-division S5 | tables 24 | slope +0.101 | R2 0.357 | residual var 0.125 | strongest club champion 20.8% (SE 8.3%)
SEASON after gate one-division tier 1 S1 | tables 24 | slope +0.080 | R2 0.310 | residual var 0.108 | strongest club champion 29.2% (SE 9.3%)
SEASON after gate one-division tier 1 S10 | tables 24 | slope +0.100 | R2 0.334 | residual var 0.120 | strongest club champion 20.8% (SE 8.3%)
SEASON after gate one-division tier 1 S2+ | tables 216 | slope +0.102 | R2 0.342 | residual var 0.131 | strongest club champion 15.7% (SE 2.5%)
SEASON after gate one-division tier 1 S5 | tables 24 | slope +0.101 | R2 0.357 | residual var 0.125 | strongest club champion 20.8% (SE 8.3%)
SEASON after gate two-division S1 | tables 24 | slope +0.100 | R2 0.335 | residual var 0.152 | strongest club champion 16.7% (SE 7.6%)
SEASON after gate two-division S10 | tables 24 | slope +0.071 | R2 0.210 | residual var 0.111 | strongest club champion 8.3% (SE 5.6%)
SEASON after gate two-division S2+ | tables 216 | slope +0.076 | R2 0.216 | residual var 0.128 | strongest club champion 12.5% (SE 2.3%)
SEASON after gate two-division S5 | tables 24 | slope +0.087 | R2 0.278 | residual var 0.117 | strongest club champion 20.8% (SE 8.3%)
SEASON after gate two-division tier 1 S1 | tables 12 | slope +0.112 | R2 0.367 | residual var 0.161 | strongest club champion 8.3% (SE 8.0%)
SEASON after gate two-division tier 1 S10 | tables 12 | slope +0.065 | R2 0.157 | residual var 0.121 | strongest club champion 0.0% (SE 0.0%)
SEASON after gate two-division tier 1 S2+ | tables 108 | slope +0.078 | R2 0.203 | residual var 0.136 | strongest club champion 9.3% (SE 2.8%)
SEASON after gate two-division tier 1 S5 | tables 12 | slope +0.088 | R2 0.260 | residual var 0.127 | strongest club champion 33.3% (SE 13.6%)
SEASON after gate two-division tier 2 S1 | tables 12 | slope +0.089 | R2 0.306 | residual var 0.141 | strongest club champion 25.0% (SE 12.5%)
SEASON after gate two-division tier 2 S10 | tables 12 | slope +0.076 | R2 0.267 | residual var 0.101 | strongest club champion 16.7% (SE 10.8%)
SEASON after gate two-division tier 2 S2+ | tables 108 | slope +0.075 | R2 0.230 | residual var 0.119 | strongest club champion 15.7% (SE 3.5%)
SEASON after gate two-division tier 2 S5 | tables 12 | slope +0.085 | R2 0.297 | residual var 0.108 | strongest club champion 8.3% (SE 8.0%)
WORLD after gate start of S1 | worlds 12 | s 0.0165 [0.0121-0.0209] a 0.0627 [0.0559-0.0693] mean 69.0993 [68.9840-69.2380] wonderkids 0.0012 [0.0003-0.0017] top_fifth_s 0.5693 [0.5122-0.6383] bottom_fifth_s 0.0084 [0.0000-0.0312] free_agents_s 0.0464 [0.0000-0.0870] free_agents_a 0.1774 [0.1508-0.2164]
WORLD after gate start of S2 | worlds 12 | s 0.0125 [0.0090-0.0164] a 0.0526 [0.0465-0.0598] mean 68.5988 [68.4800-68.7190] wonderkids 0.0017 [0.0003-0.0024] top_fifth_s 0.5504 [0.3571-0.7000] bottom_fifth_s 0.0072 [0.0000-0.0312] free_agents_s 0.0319 [0.0000-0.0714] free_agents_a 0.1422 [0.1138-0.1702]
WORLD after gate start of S5 | worlds 12 | s 0.0066 [0.0041-0.0095] a 0.0376 [0.0333-0.0452] mean 67.7845 [67.6890-67.9490] wonderkids 0.0009 [0.0002-0.0018] top_fifth_s 0.5031 [0.3478-0.7059] bottom_fifth_s 0.0071 [0.0000-0.0500] free_agents_s 0.0332 [0.0000-0.1500] free_agents_a 0.1244 [0.0364-0.1716]
WORLD after gate start of S6 | worlds 12 | s 0.0055 [0.0031-0.0078] a 0.0369 [0.0306-0.0443] mean 67.7281 [67.6280-67.9230] wonderkids 0.0011 [0.0003-0.0023] top_fifth_s 0.4991 [0.2500-0.6364] bottom_fifth_s 0.0173 [0.0000-0.0588] free_agents_s 0.0257 [0.0000-0.0714] free_agents_a 0.0782 [0.0088-0.1533]
WORLD after gate start of S10 | worlds 12 | s 0.0039 [0.0017-0.0058] a 0.0349 [0.0307-0.0411] mean 67.5578 [67.4670-67.6400] wonderkids 0.0011 [0.0000-0.0021] top_fifth_s 0.5456 [0.4000-0.8000] bottom_fifth_s 0.0244 [0.0000-0.0833] free_agents_s 0.0042 [0.0000-0.0500] free_agents_a 0.0510 [0.0177-0.0762]
WORLD after gate start of S11 | worlds 12 | s 0.0042 [0.0018-0.0052] a 0.0347 [0.0302-0.0442] mean 67.4814 [67.3630-67.5880] wonderkids 0.0010 [0.0003-0.0019] top_fifth_s 0.5908 [0.3125-0.9167] bottom_fifth_s 0.0129 [0.0000-0.0833] free_agents_s 0.0000 [0.0000-0.0000] free_agents_a 0.0269 [0.0000-0.0420]

```

### shipped report
```
CLUBS before shipped AR start of S1 | tables 4 | ovr SD 2.160 (SE 0.121) mean 69.25 | reputation SD 127 mean 532 | cash p10 4.140e+06 p50 4.518e+06 | wages p50 2.663e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped BE start of S1 | tables 4 | ovr SD 2.510 (SE 0.173) mean 67.69 | reputation SD 128 mean 421 | cash p10 3.805e+06 p50 4.167e+06 | wages p50 2.439e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped BR start of S1 | tables 8 | ovr SD 2.197 (SE 0.131) mean 69.60 | reputation SD 65 mean 530 | cash p10 4.055e+06 p50 4.494e+06 | wages p50 2.638e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped DE start of S1 | tables 8 | ovr SD 1.999 (SE 0.124) mean 70.91 | reputation SD 62 mean 641 | cash p10 4.307e+06 p50 4.795e+06 | wages p50 2.765e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped ENG start of S1 | tables 8 | ovr SD 2.098 (SE 0.110) mean 71.02 | reputation SD 62 mean 641 | cash p10 4.197e+06 p50 4.820e+06 | wages p50 2.787e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped ES start of S1 | tables 8 | ovr SD 2.075 (SE 0.073) mean 70.69 | reputation SD 64 mean 640 | cash p10 4.279e+06 p50 4.750e+06 | wages p50 2.745e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped FR start of S1 | tables 8 | ovr SD 1.961 (SE 0.070) mean 69.47 | reputation SD 65 mean 532 | cash p10 4.132e+06 p50 4.517e+06 | wages p50 2.639e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped HR start of S1 | tables 4 | ovr SD 2.556 (SE 0.203) mean 67.84 | reputation SD 127 mean 424 | cash p10 3.843e+06 p50 4.257e+06 | wages p50 2.500e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped IE start of S1 | tables 4 | ovr SD 2.410 (SE 0.220) mean 66.38 | reputation SD 122 mean 322 | cash p10 3.691e+06 p50 4.054e+06 | wages p50 2.382e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped IT start of S1 | tables 8 | ovr SD 1.905 (SE 0.076) mean 70.90 | reputation SD 62 mean 642 | cash p10 4.331e+06 p50 4.781e+06 | wages p50 2.767e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped NIR start of S1 | tables 4 | ovr SD 2.330 (SE 0.198) mean 66.17 | reputation SD 123 mean 321 | cash p10 3.621e+06 p50 4.054e+06 | wages p50 2.387e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped NL start of S1 | tables 4 | ovr SD 2.900 (SE 0.113) mean 69.47 | reputation SD 128 mean 531 | cash p10 4.111e+06 p50 4.633e+06 | wages p50 2.708e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped PT start of S1 | tables 4 | ovr SD 2.649 (SE 0.172) mean 69.55 | reputation SD 127 mean 529 | cash p10 3.935e+06 p50 4.534e+06 | wages p50 2.641e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped SCO start of S1 | tables 4 | ovr SD 2.155 (SE 0.122) mean 68.17 | reputation SD 130 mean 422 | cash p10 3.889e+06 p50 4.305e+06 | wages p50 2.525e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped SE start of S1 | tables 4 | ovr SD 2.269 (SE 0.216) mean 67.87 | reputation SD 132 mean 419 | cash p10 3.761e+06 p50 4.266e+06 | wages p50 2.486e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped WAL start of S1 | tables 4 | ovr SD 2.234 (SE 0.118) mean 66.86 | reputation SD 125 mean 320 | cash p10 3.617e+06 p50 4.133e+06 | wages p50 2.434e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped one-division start of S1 | tables 40 | ovr SD 2.428 (SE 0.054) mean 67.93 | reputation SD 127 mean 424 | cash p10 3.790e+06 p50 4.276e+06 | wages p50 2.509e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped one-division start of S2 | tables 40 | ovr SD 2.263 (SE 0.081) mean 67.73 | reputation SD 141 mean 424 | cash p10 4.736e+06 p50 9.912e+06 | wages p50 2.730e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before shipped one-division start of S5 | tables 40 | ovr SD 2.040 (SE 0.042) mean 68.09 | reputation SD 168 mean 425 | cash p10 -3.578e+06 p50 1.598e+07 | wages p50 3.267e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before shipped one-division start of S6 | tables 40 | ovr SD 2.104 (SE 0.037) mean 68.29 | reputation SD 175 mean 425 | cash p10 -8.143e+06 p50 1.555e+07 | wages p50 3.557e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before shipped one-division start of S10 | tables 40 | ovr SD 2.255 (SE 0.048) mean 68.59 | reputation SD 199 mean 427 | cash p10 -3.498e+07 p50 7.316e+06 | wages p50 3.747e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before shipped one-division start of S11 | tables 40 | ovr SD 2.199 (SE 0.040) mean 68.64 | reputation SD 204 mean 428 | cash p10 -4.225e+07 p50 3.613e+06 | wages p50 3.747e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before shipped one-division tier 1 start of S1 | tables 40 | ovr SD 2.428 (SE 0.054) mean 67.93 | reputation SD 127 mean 424 | cash p10 3.790e+06 p50 4.276e+06 | wages p50 2.509e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped one-division tier 1 start of S2 | tables 40 | ovr SD 2.263 (SE 0.081) mean 67.73 | reputation SD 141 mean 424 | cash p10 4.736e+06 p50 9.912e+06 | wages p50 2.730e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before shipped one-division tier 1 start of S5 | tables 40 | ovr SD 2.040 (SE 0.042) mean 68.09 | reputation SD 168 mean 425 | cash p10 -3.578e+06 p50 1.598e+07 | wages p50 3.267e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before shipped one-division tier 1 start of S6 | tables 40 | ovr SD 2.104 (SE 0.037) mean 68.29 | reputation SD 175 mean 425 | cash p10 -8.143e+06 p50 1.555e+07 | wages p50 3.557e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before shipped one-division tier 1 start of S10 | tables 40 | ovr SD 2.255 (SE 0.048) mean 68.59 | reputation SD 199 mean 427 | cash p10 -3.498e+07 p50 7.316e+06 | wages p50 3.747e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before shipped one-division tier 1 start of S11 | tables 40 | ovr SD 2.199 (SE 0.040) mean 68.64 | reputation SD 204 mean 428 | cash p10 -4.225e+07 p50 3.613e+06 | wages p50 3.747e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before shipped two-division start of S1 | tables 48 | ovr SD 2.041 (SE 0.026) mean 70.43 | reputation SD 63 mean 604 | cash p10 4.181e+06 p50 4.696e+06 | wages p50 2.721e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped two-division start of S2 | tables 48 | ovr SD 1.978 (SE 0.039) mean 70.31 | reputation SD 91 mean 604 | cash p10 5.462e+06 p50 1.294e+07 | wages p50 2.968e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before shipped two-division start of S5 | tables 48 | ovr SD 1.935 (SE 0.055) mean 70.57 | reputation SD 115 mean 604 | cash p10 8.555e+06 p50 2.457e+07 | wages p50 3.572e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before shipped two-division start of S6 | tables 48 | ovr SD 1.925 (SE 0.054) mean 70.79 | reputation SD 123 mean 604 | cash p10 6.791e+06 p50 2.562e+07 | wages p50 3.883e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before shipped two-division start of S10 | tables 48 | ovr SD 2.003 (SE 0.069) mean 70.98 | reputation SD 144 mean 602 | cash p10 -9.611e+06 p50 2.333e+07 | wages p50 4.087e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before shipped two-division start of S11 | tables 48 | ovr SD 2.007 (SE 0.043) mean 70.96 | reputation SD 139 mean 601 | cash p10 -1.394e+07 p50 2.187e+07 | wages p50 4.070e+05 | squad p10 25 p50 26 | unrated 0
CLUBS before shipped two-division tier 1 start of S1 | tables 24 | ovr SD 2.077 (SE 0.054) mean 71.85 | reputation SD 64 mean 712 | cash p10 4.474e+06 p50 5.006e+06 | wages p50 2.837e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped two-division tier 1 start of S2 | tables 24 | ovr SD 1.990 (SE 0.095) mean 71.53 | reputation SD 93 mean 710 | cash p10 6.554e+06 p50 1.517e+07 | wages p50 3.076e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before shipped two-division tier 1 start of S5 | tables 24 | ovr SD 1.926 (SE 0.090) mean 71.58 | reputation SD 117 mean 727 | cash p10 1.316e+07 p50 2.950e+07 | wages p50 3.681e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before shipped two-division tier 1 start of S6 | tables 24 | ovr SD 1.894 (SE 0.090) mean 71.81 | reputation SD 123 mean 729 | cash p10 1.285e+07 p50 3.062e+07 | wages p50 3.985e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before shipped two-division tier 1 start of S10 | tables 24 | ovr SD 1.917 (SE 0.085) mean 71.94 | reputation SD 142 mean 739 | cash p10 7.367e+05 p50 3.148e+07 | wages p50 4.161e+05 | squad p10 25 p50 26 | unrated 0
CLUBS before shipped two-division tier 1 start of S11 | tables 24 | ovr SD 1.885 (SE 0.050) mean 71.93 | reputation SD 136 mean 750 | cash p10 -2.786e+05 p50 3.243e+07 | wages p50 4.130e+05 | squad p10 25 p50 26 | unrated 0
CLUBS before shipped two-division tier 2 start of S1 | tables 24 | ovr SD 2.005 (SE 0.058) mean 69.01 | reputation SD 63 mean 497 | cash p10 4.088e+06 p50 4.472e+06 | wages p50 2.623e+05 | squad p10 23 p50 23 | unrated 0
CLUBS before shipped two-division tier 2 start of S2 | tables 24 | ovr SD 1.965 (SE 0.073) mean 69.09 | reputation SD 88 mean 498 | cash p10 4.694e+06 p50 1.093e+07 | wages p50 2.892e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before shipped two-division tier 2 start of S5 | tables 24 | ovr SD 1.945 (SE 0.021) mean 69.56 | reputation SD 113 mean 481 | cash p10 6.160e+06 p50 1.998e+07 | wages p50 3.488e+05 | squad p10 24 p50 25 | unrated 0
CLUBS before shipped two-division tier 2 start of S6 | tables 24 | ovr SD 1.955 (SE 0.027) mean 69.78 | reputation SD 122 mean 478 | cash p10 4.202e+06 p50 1.994e+07 | wages p50 3.791e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before shipped two-division tier 2 start of S10 | tables 24 | ovr SD 2.086 (SE 0.070) mean 70.02 | reputation SD 146 mean 465 | cash p10 -1.564e+07 p50 1.413e+07 | wages p50 4.019e+05 | squad p10 24 p50 26 | unrated 0
CLUBS before shipped two-division tier 2 start of S11 | tables 24 | ovr SD 2.121 (SE 0.120) mean 69.99 | reputation SD 141 mean 453 | cash p10 -2.137e+07 p50 1.174e+07 | wages p50 4.010e+05 | squad p10 24 p50 26 | unrated 0
OVERLAP before shipped start of S1 | second-division clubs above the first's median: mean 1.50 max 5
OVERLAP before shipped start of S2 | second-division clubs above the first's median: mean 2.21 max 7
OVERLAP before shipped start of S5 | second-division clubs above the first's median: mean 3.50 max 8
OVERLAP before shipped start of S6 | second-division clubs above the first's median: mean 2.92 max 8
OVERLAP before shipped start of S10 | second-division clubs above the first's median: mean 3.42 max 9
OVERLAP before shipped start of S11 | second-division clubs above the first's median: mean 3.79 max 8
SEASON before shipped one-division S1 | tables 40 | slope +0.087 | R2 0.242 | residual var 0.141 | strongest club champion 20.0% (SE 6.3%)
SEASON before shipped one-division S10 | tables 40 | slope +0.093 | R2 0.272 | residual var 0.117 | strongest club champion 25.0% (SE 6.8%)
SEASON before shipped one-division S2+ | tables 360 | slope +0.100 | R2 0.254 | residual var 0.139 | strongest club champion 16.4% (SE 2.0%)
SEASON before shipped one-division S5 | tables 40 | slope +0.102 | R2 0.232 | residual var 0.142 | strongest club champion 12.5% (SE 5.2%)
SEASON before shipped one-division tier 1 S1 | tables 40 | slope +0.087 | R2 0.242 | residual var 0.141 | strongest club champion 20.0% (SE 6.3%)
SEASON before shipped one-division tier 1 S10 | tables 40 | slope +0.093 | R2 0.272 | residual var 0.117 | strongest club champion 25.0% (SE 6.8%)
SEASON before shipped one-division tier 1 S2+ | tables 360 | slope +0.100 | R2 0.254 | residual var 0.139 | strongest club champion 16.4% (SE 2.0%)
SEASON before shipped one-division tier 1 S5 | tables 40 | slope +0.102 | R2 0.232 | residual var 0.142 | strongest club champion 12.5% (SE 5.2%)
SEASON before shipped two-division S1 | tables 48 | slope +0.087 | R2 0.165 | residual var 0.161 | strongest club champion 27.1% (SE 6.4%)
SEASON before shipped two-division S10 | tables 48 | slope +0.069 | R2 0.145 | residual var 0.112 | strongest club champion 14.6% (SE 5.1%)
SEASON before shipped two-division S2+ | tables 432 | slope +0.068 | R2 0.124 | residual var 0.131 | strongest club champion 15.7% (SE 1.8%)
SEASON before shipped two-division S5 | tables 48 | slope +0.078 | R2 0.154 | residual var 0.127 | strongest club champion 16.7% (SE 5.4%)
SEASON before shipped two-division tier 1 S1 | tables 24 | slope +0.089 | R2 0.173 | residual var 0.161 | strongest club champion 16.7% (SE 7.6%)
SEASON before shipped two-division tier 1 S10 | tables 24 | slope +0.059 | R2 0.092 | residual var 0.124 | strongest club champion 4.2% (SE 4.1%)
SEASON before shipped two-division tier 1 S2+ | tables 216 | slope +0.070 | R2 0.116 | residual var 0.138 | strongest club champion 15.3% (SE 2.4%)
SEASON before shipped two-division tier 1 S5 | tables 24 | slope +0.088 | R2 0.178 | residual var 0.133 | strongest club champion 16.7% (SE 7.6%)
SEASON before shipped two-division tier 2 S1 | tables 24 | slope +0.086 | R2 0.156 | residual var 0.161 | strongest club champion 37.5% (SE 9.9%)
SEASON before shipped two-division tier 2 S10 | tables 24 | slope +0.077 | R2 0.208 | residual var 0.099 | strongest club champion 25.0% (SE 8.8%)
SEASON before shipped two-division tier 2 S2+ | tables 216 | slope +0.067 | R2 0.132 | residual var 0.125 | strongest club champion 16.2% (SE 2.5%)
SEASON before shipped two-division tier 2 S5 | tables 24 | slope +0.069 | R2 0.130 | residual var 0.120 | strongest club champion 16.7% (SE 7.6%)
WORLD before shipped start of S1 | worlds 4 | s 0.0231 [0.0210-0.0250] a 0.0918 [0.0878-0.0970] mean 69.7152 [69.6520-69.7670] wonderkids 0.0022 [0.0017-0.0024] top_fifth_s 0.5503 [0.5105-0.6010] bottom_fifth_s 0.0184 [0.0088-0.0345] free_agents_s 0.0142 [0.0049-0.0183] free_agents_a 0.0592 [0.0339-0.0702]
WORLD before shipped start of S2 | worlds 4 | s 0.0172 [0.0151-0.0184] a 0.0748 [0.0702-0.0788] mean 69.2692 [69.2190-69.3190] wonderkids 0.0029 [0.0027-0.0032] top_fifth_s 0.5534 [0.4926-0.6139] bottom_fifth_s 0.0191 [0.0147-0.0241] free_agents_s 0.0070 [0.0000-0.0221] free_agents_a 0.0333 [0.0149-0.0473]
WORLD before shipped start of S5 | worlds 4 | s 0.0101 [0.0082-0.0113] a 0.0548 [0.0511-0.0586] mean 68.7565 [68.6990-68.8230] wonderkids 0.0015 [0.0010-0.0020] top_fifth_s 0.5224 [0.4537-0.5630] bottom_fifth_s 0.0293 [0.0175-0.0465] free_agents_s 0.0088 [0.0000-0.0185] free_agents_a 0.0256 [0.0132-0.0360]
WORLD before shipped start of S6 | worlds 4 | s 0.0085 [0.0073-0.0099] a 0.0530 [0.0503-0.0556] mean 68.8200 [68.7610-68.8730] wonderkids 0.0014 [0.0010-0.0020] top_fifth_s 0.5523 [0.4494-0.6154] bottom_fifth_s 0.0193 [0.0105-0.0256] free_agents_s 0.0000 [0.0000-0.0000] free_agents_a 0.0053 [0.0017-0.0073]
WORLD before shipped start of S10 | worlds 4 | s 0.0074 [0.0064-0.0088] a 0.0503 [0.0483-0.0547] mean 68.8345 [68.7970-68.8570] wonderkids 0.0012 [0.0009-0.0015] top_fifth_s 0.5710 [0.5000-0.6854] bottom_fifth_s 0.0169 [0.0112-0.0297] free_agents_s 0.0000 [0.0000-0.0000] free_agents_a 0.0039 [0.0018-0.0054]
WORLD before shipped start of S11 | worlds 4 | s 0.0078 [0.0069-0.0093] a 0.0509 [0.0483-0.0547] mean 68.8165 [68.7750-68.8640] wonderkids 0.0013 [0.0012-0.0015] top_fifth_s 0.5706 [0.5060-0.6818] bottom_fifth_s 0.0275 [0.0114-0.0482] free_agents_s 0.0000 [0.0000-0.0000] free_agents_a 0.0000 [0.0000-0.0000]

CLUBS after shipped AR start of S1 | tables 4 | ovr SD 2.160 (SE 0.121) mean 69.25 | reputation SD 127 mean 532 | cash p10 4.140e+06 p50 4.518e+06 | wages p50 2.663e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped BE start of S1 | tables 4 | ovr SD 2.510 (SE 0.173) mean 67.69 | reputation SD 128 mean 421 | cash p10 3.805e+06 p50 4.167e+06 | wages p50 2.439e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped BR start of S1 | tables 8 | ovr SD 2.510 (SE 0.069) mean 69.59 | reputation SD 65 mean 530 | cash p10 3.977e+06 p50 4.509e+06 | wages p50 2.642e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped DE start of S1 | tables 8 | ovr SD 2.239 (SE 0.159) mean 70.93 | reputation SD 62 mean 641 | cash p10 4.249e+06 p50 4.800e+06 | wages p50 2.770e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped ENG start of S1 | tables 8 | ovr SD 2.457 (SE 0.076) mean 70.99 | reputation SD 62 mean 641 | cash p10 4.116e+06 p50 4.798e+06 | wages p50 2.788e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped ES start of S1 | tables 8 | ovr SD 2.571 (SE 0.054) mean 70.60 | reputation SD 64 mean 640 | cash p10 4.212e+06 p50 4.739e+06 | wages p50 2.750e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped FR start of S1 | tables 8 | ovr SD 2.405 (SE 0.076) mean 69.47 | reputation SD 65 mean 532 | cash p10 4.067e+06 p50 4.543e+06 | wages p50 2.657e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped HR start of S1 | tables 4 | ovr SD 2.556 (SE 0.203) mean 67.84 | reputation SD 127 mean 424 | cash p10 3.843e+06 p50 4.257e+06 | wages p50 2.500e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped IE start of S1 | tables 4 | ovr SD 2.410 (SE 0.220) mean 66.38 | reputation SD 122 mean 322 | cash p10 3.691e+06 p50 4.054e+06 | wages p50 2.382e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped IT start of S1 | tables 8 | ovr SD 2.349 (SE 0.046) mean 70.87 | reputation SD 62 mean 642 | cash p10 4.289e+06 p50 4.765e+06 | wages p50 2.763e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped NIR start of S1 | tables 4 | ovr SD 2.330 (SE 0.198) mean 66.17 | reputation SD 123 mean 321 | cash p10 3.621e+06 p50 4.054e+06 | wages p50 2.387e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped NL start of S1 | tables 4 | ovr SD 2.900 (SE 0.113) mean 69.47 | reputation SD 128 mean 531 | cash p10 4.111e+06 p50 4.633e+06 | wages p50 2.708e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped PT start of S1 | tables 4 | ovr SD 2.649 (SE 0.172) mean 69.55 | reputation SD 127 mean 529 | cash p10 3.935e+06 p50 4.534e+06 | wages p50 2.641e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped SCO start of S1 | tables 4 | ovr SD 2.155 (SE 0.122) mean 68.17 | reputation SD 130 mean 422 | cash p10 3.889e+06 p50 4.305e+06 | wages p50 2.525e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped SE start of S1 | tables 4 | ovr SD 2.269 (SE 0.216) mean 67.87 | reputation SD 132 mean 419 | cash p10 3.761e+06 p50 4.266e+06 | wages p50 2.486e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped WAL start of S1 | tables 4 | ovr SD 2.234 (SE 0.118) mean 66.86 | reputation SD 125 mean 320 | cash p10 3.617e+06 p50 4.133e+06 | wages p50 2.434e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped one-division start of S1 | tables 40 | ovr SD 2.428 (SE 0.054) mean 67.93 | reputation SD 127 mean 424 | cash p10 3.790e+06 p50 4.276e+06 | wages p50 2.509e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped one-division start of S2 | tables 40 | ovr SD 2.269 (SE 0.083) mean 67.72 | reputation SD 142 mean 424 | cash p10 4.765e+06 p50 9.839e+06 | wages p50 2.732e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after shipped one-division start of S5 | tables 40 | ovr SD 2.049 (SE 0.033) mean 68.10 | reputation SD 169 mean 425 | cash p10 -3.970e+06 p50 1.565e+07 | wages p50 3.264e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after shipped one-division start of S6 | tables 40 | ovr SD 2.106 (SE 0.052) mean 68.32 | reputation SD 176 mean 425 | cash p10 -8.391e+06 p50 1.527e+07 | wages p50 3.563e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after shipped one-division start of S10 | tables 40 | ovr SD 2.195 (SE 0.046) mean 68.57 | reputation SD 201 mean 427 | cash p10 -3.423e+07 p50 7.275e+06 | wages p50 3.742e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after shipped one-division start of S11 | tables 40 | ovr SD 2.178 (SE 0.044) mean 68.64 | reputation SD 206 mean 427 | cash p10 -4.117e+07 p50 4.278e+06 | wages p50 3.744e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after shipped one-division tier 1 start of S1 | tables 40 | ovr SD 2.428 (SE 0.054) mean 67.93 | reputation SD 127 mean 424 | cash p10 3.790e+06 p50 4.276e+06 | wages p50 2.509e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped one-division tier 1 start of S2 | tables 40 | ovr SD 2.269 (SE 0.083) mean 67.72 | reputation SD 142 mean 424 | cash p10 4.765e+06 p50 9.839e+06 | wages p50 2.732e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after shipped one-division tier 1 start of S5 | tables 40 | ovr SD 2.049 (SE 0.033) mean 68.10 | reputation SD 169 mean 425 | cash p10 -3.970e+06 p50 1.565e+07 | wages p50 3.264e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after shipped one-division tier 1 start of S6 | tables 40 | ovr SD 2.106 (SE 0.052) mean 68.32 | reputation SD 176 mean 425 | cash p10 -8.391e+06 p50 1.527e+07 | wages p50 3.563e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after shipped one-division tier 1 start of S10 | tables 40 | ovr SD 2.195 (SE 0.046) mean 68.57 | reputation SD 201 mean 427 | cash p10 -3.423e+07 p50 7.275e+06 | wages p50 3.742e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after shipped one-division tier 1 start of S11 | tables 40 | ovr SD 2.178 (SE 0.044) mean 68.64 | reputation SD 206 mean 427 | cash p10 -4.117e+07 p50 4.278e+06 | wages p50 3.744e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after shipped two-division start of S1 | tables 48 | ovr SD 2.424 (SE 0.017) mean 70.41 | reputation SD 63 mean 604 | cash p10 4.132e+06 p50 4.689e+06 | wages p50 2.722e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped two-division start of S2 | tables 48 | ovr SD 2.237 (SE 0.070) mean 70.27 | reputation SD 86 mean 604 | cash p10 5.347e+06 p50 1.296e+07 | wages p50 2.971e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after shipped two-division start of S5 | tables 48 | ovr SD 2.222 (SE 0.063) mean 70.55 | reputation SD 113 mean 604 | cash p10 9.009e+06 p50 2.444e+07 | wages p50 3.568e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after shipped two-division start of S6 | tables 48 | ovr SD 2.161 (SE 0.067) mean 70.76 | reputation SD 121 mean 604 | cash p10 6.626e+06 p50 2.574e+07 | wages p50 3.888e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after shipped two-division start of S10 | tables 48 | ovr SD 2.042 (SE 0.034) mean 71.01 | reputation SD 137 mean 602 | cash p10 -8.337e+06 p50 2.245e+07 | wages p50 4.083e+05 | squad p10 25 p50 26 | unrated 0
CLUBS after shipped two-division start of S11 | tables 48 | ovr SD 2.057 (SE 0.029) mean 70.93 | reputation SD 143 mean 601 | cash p10 -1.226e+07 p50 2.156e+07 | wages p50 4.053e+05 | squad p10 25 p50 26 | unrated 0
CLUBS after shipped two-division tier 1 start of S1 | tables 24 | ovr SD 2.480 (SE 0.081) mean 71.89 | reputation SD 64 mean 712 | cash p10 4.434e+06 p50 5.008e+06 | wages p50 2.840e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped two-division tier 1 start of S2 | tables 24 | ovr SD 2.327 (SE 0.165) mean 71.78 | reputation SD 87 mean 713 | cash p10 7.235e+06 p50 1.554e+07 | wages p50 3.078e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after shipped two-division tier 1 start of S5 | tables 24 | ovr SD 2.198 (SE 0.120) mean 71.76 | reputation SD 117 mean 728 | cash p10 1.534e+07 p50 2.909e+07 | wages p50 3.687e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after shipped two-division tier 1 start of S6 | tables 24 | ovr SD 2.085 (SE 0.109) mean 71.97 | reputation SD 121 mean 730 | cash p10 1.441e+07 p50 3.130e+07 | wages p50 4.006e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after shipped two-division tier 1 start of S10 | tables 24 | ovr SD 1.912 (SE 0.051) mean 72.20 | reputation SD 134 mean 743 | cash p10 5.485e+06 p50 3.088e+07 | wages p50 4.165e+05 | squad p10 25 p50 26 | unrated 0
CLUBS after shipped two-division tier 1 start of S11 | tables 24 | ovr SD 1.939 (SE 0.031) mean 72.13 | reputation SD 139 mean 741 | cash p10 2.152e+06 p50 3.079e+07 | wages p50 4.149e+05 | squad p10 25 p50 26 | unrated 0
CLUBS after shipped two-division tier 2 start of S1 | tables 24 | ovr SD 2.367 (SE 0.063) mean 68.92 | reputation SD 63 mean 497 | cash p10 4.010e+06 p50 4.459e+06 | wages p50 2.619e+05 | squad p10 23 p50 23 | unrated 0
CLUBS after shipped two-division tier 2 start of S2 | tables 24 | ovr SD 2.144 (SE 0.091) mean 68.75 | reputation SD 86 mean 496 | cash p10 4.628e+06 p50 1.049e+07 | wages p50 2.876e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after shipped two-division tier 2 start of S5 | tables 24 | ovr SD 2.246 (SE 0.033) mean 69.35 | reputation SD 110 mean 481 | cash p10 5.614e+06 p50 1.965e+07 | wages p50 3.453e+05 | squad p10 24 p50 25 | unrated 0
CLUBS after shipped two-division tier 2 start of S6 | tables 24 | ovr SD 2.234 (SE 0.117) mean 69.56 | reputation SD 120 mean 478 | cash p10 3.046e+06 p50 2.041e+07 | wages p50 3.796e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after shipped two-division tier 2 start of S10 | tables 24 | ovr SD 2.165 (SE 0.025) mean 69.83 | reputation SD 139 mean 461 | cash p10 -1.550e+07 p50 1.404e+07 | wages p50 3.980e+05 | squad p10 24 p50 26 | unrated 0
CLUBS after shipped two-division tier 2 start of S11 | tables 24 | ovr SD 2.169 (SE 0.056) mean 69.74 | reputation SD 146 mean 460 | cash p10 -2.072e+07 p50 1.129e+07 | wages p50 3.955e+05 | squad p10 24 p50 26 | unrated 0
OVERLAP after shipped start of S1 | second-division clubs above the first's median: mean 1.96 max 5
OVERLAP after shipped start of S2 | second-division clubs above the first's median: mean 1.50 max 4
OVERLAP after shipped start of S5 | second-division clubs above the first's median: mean 2.92 max 8
OVERLAP after shipped start of S6 | second-division clubs above the first's median: mean 3.33 max 6
OVERLAP after shipped start of S10 | second-division clubs above the first's median: mean 2.88 max 6
OVERLAP after shipped start of S11 | second-division clubs above the first's median: mean 2.71 max 8
SEASON after shipped one-division S1 | tables 40 | slope +0.087 | R2 0.229 | residual var 0.149 | strongest club champion 22.5% (SE 6.6%)
SEASON after shipped one-division S10 | tables 40 | slope +0.091 | R2 0.252 | residual var 0.118 | strongest club champion 17.5% (SE 6.0%)
SEASON after shipped one-division S2+ | tables 360 | slope +0.096 | R2 0.237 | residual var 0.140 | strongest club champion 18.1% (SE 2.0%)
SEASON after shipped one-division S5 | tables 40 | slope +0.100 | R2 0.226 | residual var 0.143 | strongest club champion 10.0% (SE 4.7%)
SEASON after shipped one-division tier 1 S1 | tables 40 | slope +0.087 | R2 0.229 | residual var 0.149 | strongest club champion 22.5% (SE 6.6%)
SEASON after shipped one-division tier 1 S10 | tables 40 | slope +0.091 | R2 0.252 | residual var 0.118 | strongest club champion 17.5% (SE 6.0%)
SEASON after shipped one-division tier 1 S2+ | tables 360 | slope +0.096 | R2 0.237 | residual var 0.140 | strongest club champion 18.1% (SE 2.0%)
SEASON after shipped one-division tier 1 S5 | tables 40 | slope +0.100 | R2 0.226 | residual var 0.143 | strongest club champion 10.0% (SE 4.7%)
SEASON after shipped two-division S1 | tables 48 | slope +0.094 | R2 0.260 | residual var 0.148 | strongest club champion 10.4% (SE 4.4%)
SEASON after shipped two-division S10 | tables 48 | slope +0.071 | R2 0.167 | residual var 0.104 | strongest club champion 10.4% (SE 4.4%)
SEASON after shipped two-division S2+ | tables 432 | slope +0.076 | R2 0.174 | residual var 0.128 | strongest club champion 14.1% (SE 1.7%)
SEASON after shipped two-division S5 | tables 48 | slope +0.076 | R2 0.189 | residual var 0.122 | strongest club champion 14.6% (SE 5.1%)
SEASON after shipped two-division tier 1 S1 | tables 24 | slope +0.090 | R2 0.251 | residual var 0.148 | strongest club champion 12.5% (SE 6.8%)
SEASON after shipped two-division tier 1 S10 | tables 24 | slope +0.066 | R2 0.121 | residual var 0.114 | strongest club champion 12.5% (SE 6.8%)
SEASON after shipped two-division tier 1 S2+ | tables 216 | slope +0.075 | R2 0.159 | residual var 0.135 | strongest club champion 14.8% (SE 2.4%)
SEASON after shipped two-division tier 1 S5 | tables 24 | slope +0.077 | R2 0.182 | residual var 0.130 | strongest club champion 12.5% (SE 6.8%)
SEASON after shipped two-division tier 2 S1 | tables 24 | slope +0.099 | R2 0.269 | residual var 0.148 | strongest club champion 8.3% (SE 5.6%)
SEASON after shipped two-division tier 2 S10 | tables 24 | slope +0.074 | R2 0.218 | residual var 0.093 | strongest club champion 8.3% (SE 5.6%)
SEASON after shipped two-division tier 2 S2+ | tables 216 | slope +0.076 | R2 0.190 | residual var 0.120 | strongest club champion 13.4% (SE 2.3%)
SEASON after shipped two-division tier 2 S5 | tables 24 | slope +0.075 | R2 0.198 | residual var 0.114 | strongest club champion 16.7% (SE 7.6%)
WORLD after shipped start of S1 | worlds 4 | s 0.0235 [0.0213-0.0252] a 0.0905 [0.0867-0.0941] mean 69.7145 [69.6550-69.7630] wonderkids 0.0023 [0.0017-0.0028] top_fifth_s 0.6142 [0.5803-0.6881] bottom_fifth_s 0.0157 [0.0088-0.0297] free_agents_s 0.0139 [0.0050-0.0175] free_agents_a 0.0599 [0.0346-0.0711]
WORLD after shipped start of S2 | worlds 4 | s 0.0174 [0.0159-0.0186] a 0.0751 [0.0713-0.0781] mean 69.2688 [69.2230-69.3090] wonderkids 0.0029 [0.0026-0.0031] top_fifth_s 0.6072 [0.5315-0.6839] bottom_fifth_s 0.0147 [0.0060-0.0210] free_agents_s 0.0068 [0.0000-0.0210] free_agents_a 0.0334 [0.0163-0.0466]
WORLD after shipped start of S5 | worlds 4 | s 0.0098 [0.0087-0.0109] a 0.0560 [0.0523-0.0588] mean 68.7567 [68.6990-68.8360] wonderkids 0.0015 [0.0014-0.0016] top_fifth_s 0.5865 [0.5333-0.6261] bottom_fifth_s 0.0287 [0.0220-0.0381] free_agents_s 0.0091 [0.0000-0.0190] free_agents_a 0.0200 [0.0097-0.0245]
WORLD after shipped start of S6 | worlds 4 | s 0.0085 [0.0076-0.0094] a 0.0537 [0.0503-0.0566] mean 68.8162 [68.7590-68.8750] wonderkids 0.0013 [0.0010-0.0015] top_fifth_s 0.6109 [0.5778-0.6341] bottom_fifth_s 0.0214 [0.0108-0.0333] free_agents_s 0.0000 [0.0000-0.0000] free_agents_a 0.0031 [0.0016-0.0053]
WORLD after shipped start of S10 | worlds 4 | s 0.0079 [0.0068-0.0087] a 0.0506 [0.0484-0.0554] mean 68.8395 [68.7960-68.8790] wonderkids 0.0014 [0.0010-0.0016] top_fifth_s 0.5836 [0.5114-0.6632] bottom_fifth_s 0.0333 [0.0105-0.0500] free_agents_s 0.0000 [0.0000-0.0000] free_agents_a 0.0026 [0.0000-0.0052]
WORLD after shipped start of S11 | worlds 4 | s 0.0083 [0.0078-0.0088] a 0.0516 [0.0484-0.0571] mean 68.8187 [68.7800-68.8680] wonderkids 0.0014 [0.0012-0.0016] top_fifth_s 0.5565 [0.4945-0.6224] bottom_fifth_s 0.0261 [0.0000-0.0600] free_agents_s 0.0027 [0.0000-0.0110] free_agents_a 0.0000 [0.0000-0.0000]

```
