import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import kickoff
import manual
import ui
import io


class Kickoff(unittest.TestCase):
    def test_import_and_study(self):
        result=manual.draft(Path('kickoff/example.txt').read_bytes())
        self.assertEqual(result['rows'][-1]['kind'],'finish')
        self.assertIn('action A2 0 12 3 -',result['game'])
        self.assertNotIn('A2:',next(l for l in result['game'].splitlines() if l.startswith('robot ')))
        with self.assertRaises(ValueError):
            kickoff.study(result['game'],2,42)
        game=result['game'].replace('# UNREVIEWED','# Reviewed')
        game+='resource volume 10\nuses Score1 volume 6\nuses Finish2 volume 6\n'
        with tempfile.TemporaryDirectory() as d,patch.object(ui,'root',Path(d)):
            folder=Path(d)/'10'
            folder.mkdir()
            (folder/'match.txt').write_text('42 2')
            (folder/'season.game').write_text(game)
            handler=object.__new__(ui.Viewer)
            data=json.dumps(dict(limits=list(kickoff.LIMITS.values()),estimates={})).encode()
            handler.headers={'Origin':'http://127.0.0.1:8765','Content-Length':str(len(data))}
            handler.path='/study/10/kickoff'
            handler.rfile=io.BytesIO(data)
            handler.reply=json.loads
            result=handler.do_POST()
            self.assertIn('3 feasible designs',result['report'])
            self.assertIn('Slower pickup',result['report'])

    def test_minimax(self):
        cases={'a':{'Base':[0,0],'X':[3,3],'Y':[2,2]},
               'b':{'Base':[0,0],'X':[0,0],'Y':[2,2]}}
        costs={k:[5,1,1,1,3,0] for k in ['X','Y']}
        result=kickoff.analyze(cases,costs,list(kickoff.LIMITS.values()))
        self.assertEqual(result['choice'],'Y')
        self.assertEqual(result['worst'],1)
        with self.assertRaises(ValueError):
            kickoff.analyze(cases,costs,[0]*6)

    def test_default_pickup_does_not_move_source(self):
        src='source balls 1 2 3 4 5 6'
        self.assertEqual(kickoff.vary(src,dict(intake=.5)).strip(),'source balls 1.5 1 2 3 4 5 6')
