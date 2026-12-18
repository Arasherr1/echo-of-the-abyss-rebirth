import io
import unittest

from balance import Trial, study, summarize


class Study(unittest.TestCase):
    def test_replay(self):
        a, b = io.StringIO(), io.StringIO()
        self.assertEqual(list(study(3, 42, a)), list(study(3, 42, b)))
        self.assertEqual(a.getvalue(), b.getvalue())
        self.assertEqual(len(a.getvalue().splitlines()), 36)

    def test_no_win(self):
        result = summarize([dict(scenario="test", policy="test", outcome="timeout",
                                 ticks=2700, damage=0, starved=3)])
        self.assertIsNone(result["ttk_s"])
        self.assertEqual(result["timeouts"], 1)

    def test_rejections_are_counted_when_exhausted(self):
        trial = Trial(0)
        for _ in range(600):
            trial.step((0, 0), "dash")
        self.assertGreater(trial.starved, 0)
