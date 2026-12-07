"""The shipped Navier-Stokes lesson credits the published OpenAI solution with its smooth-forcing hypothesis.

Moved from ospreylang's website suite (videos.spec.js) with the lesson [REPO-SPLIT-NATIVE-APPS].
"""

import json
import re
import unittest
from pathlib import Path

LESSONS = Path(__file__).resolve().parents[2] / "src/osprey/packages/workbench/lessons"
SOURCE = "https://openai.com/index/navier-stokes-solution/"


class NavierLessonTests(unittest.TestCase):
    def assert_names_the_solution(self, text, label):
        for pattern in (r"Open\s?AI", r"finite.time", r"smooth forc"):
            self.assertRegex(text, re.compile(pattern, re.I), label)
        self.assertIn("Lean", text, label)

    def test_lesson_prose_credits_the_solution_and_the_classical_unforced_result(self):
        blocks = json.loads((LESSONS / "navier-stokes.json").read_text("utf-8"))["blocks"]
        prose = [block["text"] for block in blocks if block["kind"] == "prose"]
        classical = next(text for text in prose if "Leray" in text)
        self.assertRegex(classical, re.compile(r"unforced.*small|small.*unforced", re.I | re.S))
        text = " ".join(prose)
        self.assertIn(SOURCE, text)
        self.assert_names_the_solution(text, "lesson prose")
        self.assertNotRegex(text, r"remains marked Active|evaluation process would continue")

    def test_lesson_film_narrates_the_solution_and_smooth_forcing(self):
        text = (LESSONS / "media/navier-stokes/film.en.vtt").read_text("utf-8")
        self.assert_names_the_solution(text, "film captions")
        self.assertNotRegex(text, r"evaluation process continues|marked Active")


if __name__ == "__main__":
    unittest.main()
