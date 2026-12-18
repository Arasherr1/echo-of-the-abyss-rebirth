import math
import unittest

import echo_py as game


class Bindings(unittest.TestCase):
    def test_boundaries(self):
        with self.assertRaises(ValueError):
            game.Trial(game.REGION_COUNT)
        with self.assertRaises(ValueError):
            game.Trial(0, True)
        trial = game.Trial(1)
        with self.assertRaises(ValueError):
            trial.step((math.nan, 0))
        with self.assertRaises(ValueError):
            trial.step((0, 0), "spell")
        self.assertEqual(trial.fighter.position, (0., 4.))

    def test_real_spawns_and_snapshots(self):
        for i in range(game.REGION_COUNT):
            trial = game.Trial(i)
            self.assertIsInstance(trial.journey, game.Journey)
            before = trial.fighter
            self.assertIsInstance(before, game.Fighter)
            for foe, spawn in zip(trial.foes, game.region(i)["foes"], strict=True):
                self.assertIsInstance(foe, game.Foe)
                self.assertEqual((foe.kind, foe.realm, *foe.position), spawn)
            trial.step((0., -1.), "light")
            self.assertAlmostEqual(trial.fighter.position[1], 4. - 4. * game.FIXED_DT, places=6)
            self.assertLess(trial.fighter.stamina, before.stamina)
            self.assertEqual(before.position, (0., 4.))
            self.assertEqual(trial.fighter.phase, "Windup")

    def test_realms_and_boss_only(self):
        trial = game.Trial(2, boss_only=True)
        self.assertEqual([f.kind for f in trial.foes if f.hp], ["HollowKing"])
        trial.step((0., 0.), shift=True)
        self.assertTrue(trial.observe()[4])
        self.assertEqual(trial.journey.realm, "Hollow")
