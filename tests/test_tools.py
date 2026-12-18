import io
import json
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import manual
import ui

class Studies(unittest.TestCase):
    def test_rebuilt(self):
        rules=dict(auto=20,tele=140,win=3,tie=1,energized=101,supercharged=360,traversal=50)
        rows=[dict(label=k,auto=a,tele=t) for k,a,t in
              [('active HUB',1,1),('LEVEL 1',15,10),('LEVEL 2',0,20),('LEVEL 3',0,32)]]
        with patch.object(manual,'extract',return_value=(rules,rows)):
            game=manual.draft(b'')['game']
        self.assertIn('rebuilt 101 360 50',game)
        self.assertIn('action T3 0 32 3 -',game)
        with patch.object(subprocess,'run') as run:
            run.return_value.returncode=0
            self.post('/run/rebuilt/10/42',b'')
            self.assertEqual(run.call_args.args[0][1],'games/2026.game')

    def test_evolution(self):
        with tempfile.TemporaryDirectory() as directory,patch.object(ui,'root',Path(directory)):
            d=ui.root/'123'
            d.mkdir()
            (d/'match.txt').write_text('42 1')
            (d/'season.game').write_bytes(Path('games/2026-strategy.game').read_bytes())
            rows=self.post('/study/123/evolve',b'')
            self.assertTrue((d/'evolution.csv').is_file())
            self.assertEqual(len([r for r in rows if r['generation']!='test']),72)
            self.assertTrue(any(r['generation']=='test' and r['delta_rp']=='0.0000' for r in rows))

    def test_generic(self):
        result=manual.draft(b"Auto: 12 seconds\nTeleop: 130 seconds\n              AUTO   TELEOP\nCargo           10     5\nBonus\n")
        self.assertIn('match 12 130 3 1',result['game'])
        self.assertIn('action A0 10 5',result['game'])
        with tempfile.TemporaryDirectory() as directory:
            game=Path(directory)/'trial.game'
            game.write_text(result['game'])
            subprocess.run(['target/release/frcsim',game,'2','1','--sample'],check=True,stdout=subprocess.DEVNULL)
        with self.assertRaises(ValueError):
            manual.draft(b"An unrelated page")

    def post(self,path,data):
        h=object.__new__(ui.Viewer)
        h.path=path
        h.headers={'Origin':'http://127.0.0.1:8765','Content-Length':str(len(data))}
        h.rfile=io.BytesIO(data)
        h.reply=lambda msg:json.loads(msg)
        h.send_error=lambda code:code
        return h.do_POST()

    def test_routes(self):
        self.assertIn('error',self.post('/manual',b'no scoring rules'))
        with tempfile.TemporaryDirectory() as directory,patch.object(ui,'root',Path(directory)):
            d=ui.root/'123'
            d.mkdir()
            (d/'match.txt').write_text('984 2')
            (d/'season.game').write_bytes(Path('games/2025-calibrated.game').read_bytes())
            (d/'results.csv').write_text('build,L2\nbuild,Base\n')
            body=b'{"candidate":"L2","other":"Base"}'
            self.assertEqual(self.post('/study/123/sensitivity',body.replace(b'L2',b'L9')),400)
            rows=self.post('/study/123/sensitivity',body)
            self.assertEqual(len(rows),22)
            self.assertEqual(rows[1]['parameter'],'nominal')
            with patch.object(subprocess,'check_output',return_value='build,events\nL2,100\nBase,100\n') as run:
                result=self.post('/study/123/events',body)
                self.assertEqual(result[1]['build'],'Base')
                self.assertEqual(run.call_args.args[0][2:], ['100','984','--events','L2','Base'])

if __name__=='__main__':
    unittest.main()
