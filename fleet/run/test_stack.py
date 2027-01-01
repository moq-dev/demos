import unittest

from stack import worker_env


class WorkerEnvironment(unittest.TestCase):
    def test_only_supervisor_consumes_moq_url(self):
        env = {"MOQ_URL": "https://relay/?jwt=test", "FLEET_ENCODER_PAIRS": "2"}
        self.assertEqual(
            worker_env(env, env["MOQ_URL"]),
            {"MOQ_CONNECT": env["MOQ_URL"], "FLEET_ENCODER_PAIRS": "2"},
        )
        self.assertEqual(
            worker_env({}, "http://local"), {"MOQ_CONNECT": "http://local"}
        )
