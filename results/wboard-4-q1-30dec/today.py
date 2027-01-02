"""today.json: the game's constants in board_fit.py's format; G-R coefficients fitted on 21-32."""
import sys, json
sys.path.insert(0, sys.argv[1]); import board_fit as bf
m, e = bf.parse(['rows/everything-21-32.txt'])
eng = {'b': 0.0827, 'h': 0.104, 'nu': 0.641}
c = dict(eng, by_mechanism={'engine': eng, 'scoreline': {'b': 0.0331, 'h': 0.138, 'nu': 0.756}}, rho=0.445, sigma=12.05)
c['gr'] = bf.gr_coefficients(bf.club_seasons(c, m, e))
json.dump(c, open('today.json', 'w'), indent=2, sort_keys=True)
