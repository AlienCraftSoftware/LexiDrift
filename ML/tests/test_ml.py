"""Without the download or a graphics card: the network here is tiny and knows nothing."""

import json
import random
import sys
from pathlib import Path

import pytest
import torch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from lexidrift_ml import deploy, places  # noqa: E402
from lexidrift_ml.data import Example, Maker, examples, rare, rare_unused, rows, sentences  # noqa: E402
from lexidrift_ml.evaluate import Gate, nearest, score  # noqa: E402
from lexidrift_ml.model import load, new, save  # noqa: E402
from lexidrift_ml.places import RELEASED, recipe  # noqa: E402
from lexidrift_ml.ways import right_not_refused, right_word  # noqa: E402
from lexidrift_ml.words import Words, distance  # noqa: E402
from RLHF import feedback, refine  # noqa: E402

RECIPE = recipe("bert-tiny")


@pytest.fixture(scope="module")
def words():
    return Words(RELEASED / "vocab.txt")


@pytest.fixture(scope="module")
def model(tmp_path_factory):
    from transformers import BertConfig, BertForMaskedLM

    torch.manual_seed(1)
    folder = tmp_path_factory.mktemp("base")
    BertForMaskedLM(
        BertConfig(hidden_size=16, num_hidden_layers=1, num_attention_heads=2, intermediate_size=16)
    ).save_pretrained(folder)
    (folder / "vocab.txt").write_bytes((RELEASED / "vocab.txt").read_bytes())
    made = new(RECIPE, folder).eval()
    made.folder = folder
    return made


def test_the_released_model_belongs_to_this_version():
    about, _ = deploy.read(RELEASED)
    assert about["version"] == places.version()
    before = deploy.today(about["lang"])
    assert about["test"]["fixed"] > before.fixed and about["test"]["spoiled"] <= before.spoiled


def test_the_simple_fixer_takes_the_closest_word_and_leaves_real_words_alone(model):
    asked = [Example("", "tabel", "table"), Example("", "form", "from"), Example("", "qzxqzx", "qzxqzx")]
    decided = nearest(model, asked)
    assert decided[0][1] == "table" and decided[2][1] == "qzxqzx"
    result = score(model, decided, Gate(-0.65, float("inf")))
    assert (result.fixed, result.wrong, result.spoiled) == (1, 0, 0)


def test_words_for_testing_were_not_used_for_learning_or_checking(words):
    used = {e.typed for part in (0, 1) for e in rare(words, part)}
    unused = {e.typed for e in rare_unused(words)}
    assert len(unused) > 500 and not used & unused


def test_a_changed_file_or_another_version_is_refused(tmp_path, model, monkeypatch):
    about = {"recipe": {**RECIPE, "name": "x.y"}}
    deploy.write(model, Gate(1.0, 2.0), about, tmp_path, model.folder)
    assert deploy.read(tmp_path)[1] == Gate(1.0, 2.0)
    monkeypatch.setattr(deploy, "version", lambda: "9.9.9")
    with pytest.raises(SystemExit, match="9.9.9"):
        deploy.read(tmp_path)
    (tmp_path / "vocab.txt").write_text("other", "utf-8")
    with pytest.raises(SystemExit, match="changed after"):
        deploy.read(tmp_path)


def test_no_sentence_is_in_two_parts():
    learn, check, test = map(set, sentences("en"))
    assert learn and check and test
    assert not (learn & check or learn & test or check & test)


def test_candidates(words):
    assert distance("teh", "the") < distance("tex", "the")
    for typed, meant in [("teh", "the"), ("recieve", "receive"), ("hoe", "how"), ("saw", "was"), ("hear", "here")]:
        found = words.candidates(typed, 12)
        assert found[0] == typed and meant in found and len(set(found)) == len(found) <= 12
    assert words.candidates("x" * 40, 12) == ("x" * 40,)


def test_examples_always_hold_the_right_word(words):
    maker = Maker(sentences("en")[0], words, RECIPE["data"], 12, random.Random(1))
    made = [maker.one() for _ in range(500)]
    assert all(e.right in e.choices and e.typed == e.choices[0] for e in made)
    assert any(e.hidden for e in made) and any(e.typed != e.right for e in made)
    assert all(e.after == "" for e in examples(rows("en")[:50], after=0)), "the keyboard cannot see what comes next"


def test_saving_and_loading_gives_the_same_scores(model, tmp_path, words):
    batch = [Example("i would like", "teh", "the", choices=words.candidates("teh", 12))]
    save(model, tmp_path / "m.safetensors")
    again = load(RECIPE, model.folder, tmp_path / "m.safetensors")
    with torch.no_grad():
        assert torch.allclose(model.score(batch), again.score(batch))
        assert model.score(batch * 2).shape == (2, 12)


def test_the_gate(model):
    gate, typo, real = Gate(1.0, 2.0), Example("", "teh", "the"), Example("", "form", "form")
    decided = [(typo, "the", 1.5), (typo, "ten", 0.5), (real, "from", 99.0)]
    s = score(model, decided, gate)
    assert (s.fixed, s.mistakes, s.spoiled, s.right_words) == (1, 2, 0, 1)
    own = frozenset({("form", "from")})
    assert score(model, decided, gate, own).spoiled == 1, "only for a person who mixes these up"


def test_a_refused_word_loses(words):
    e = Example("", "teh", "the", refused="ten", choices=words.candidates("teh", 12))
    scores = torch.zeros(1, 12, requires_grad=True)
    right_not_refused(scores, [e]).backward()
    grad, plain = scores.grad[0].clone(), torch.zeros(1, 12, requires_grad=True)
    right_word(plain, [e]).backward()
    refused = e.choices.index("ten")
    assert grad[refused] > plain.grad[0][refused] > 0 > grad[e.choices.index("the")]


def test_reading_corrections(tmp_path, words):
    pair = {"lang": "en", "typed": "teh", "word": "the"}
    (tmp_path / "noticed.json").write_text(json.dumps({"words": [pair, {**pair, "lang": "ar"}]}), "utf-8")
    lines = [
        {"lang": "en", "before": "see you", "typed": "Teh", "right": "The", "refused": "there"},
        {"lang": "en", "typed": "don't", "right": "do"},
        {"lang": "en", "typed": "lexidrift", "right": "lexidrift", "refused": "lexis"},
    ]
    (tmp_path / feedback.FILE).write_text("\n".join(map(json.dumps, lines)), "utf-8")
    found = feedback.read(tmp_path, words, 12, "en")
    assert [(e.typed, e.right, e.refused) for e in found] == [
        ("teh", "the", None),
        ("teh", "the", "there"),
        ("lexidrift", "lexidrift", "lexis"),
    ]
    assert all(e.right in e.choices and (e.refused or e.right) in e.choices and len(e.choices) <= 12 for e in found)
    assert refine.swaps(found) == {("teh", "the")}


def test_own_models_stay_out_of_the_repo_and_can_go_back(tmp_path):
    with pytest.raises(SystemExit, match="may not be put in the repo"):
        refine.refine(places.ML / "RLHF")
    store = tmp_path / "model"
    for number in "12":
        (store / number).mkdir(parents=True)
    (store / refine.CURRENT).write_text("2", "utf-8")
    refine.back(tmp_path)
    assert refine.current(tmp_path) == store / "1"
    refine.back(tmp_path)
    assert refine.current(tmp_path) == RELEASED
    with pytest.raises(SystemExit):
        refine.back(tmp_path)


def test_better():
    from lexidrift_ml.evaluate import Score

    def pair(fixed, spoiled, everyone):
        return Score(10, fixed, 0, 5, spoiled), Score(100, everyone, 0, 100, 0)

    assert refine.better(pair(3, 0, 50), pair(4, 0, 50))
    assert not refine.better(pair(3, 0, 50), pair(3, 0, 60)), "not better for this person"
    assert not refine.better(pair(3, 0, 50), pair(5, 1, 50)), "spoils a word"
    assert not refine.better(pair(3, 0, 50), pair(5, 0, 40)), "forgets ordinary text"
