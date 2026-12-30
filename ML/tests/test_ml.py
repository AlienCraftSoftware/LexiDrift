"""Without the download or a graphics card: the network here is tiny and knows nothing."""

import json
import random
import subprocess
import sys
from pathlib import Path

import numpy as np
import pytest
import torch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from lexidrift_ml import deploy, evaluate, fair, places, proof, texts, train  # noqa: E402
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


def test_texts_are_kept_only_when_they_are_the_named_ones(tmp_path):
    (tmp_path / "server").mkdir()
    (tmp_path / "server" / "a.txt").write_text("one", "utf-8")
    file, kept = tmp_path / "sources.toml", tmp_path / "download" / "some" / "a.txt"
    where = (tmp_path / "server").as_uri()
    other = '[other]\ngot = ""\nmade = ""\n\n[other.files]\n"a.txt" = ""\n'
    file.write_text(
        f'[some]\nfrom = "{where}/"\nchanges = true\ngot = ""\nmade = ""\n\n[some.files]\n"a.txt" = ""\n\n{other}', "utf-8"
    )
    with pytest.raises(SystemExit, match="never downloaded"):
        texts.get("some", file, tmp_path / "download")
    texts.renew("some", file, tmp_path / "download")
    assert texts.sources(file)["some"]["files"]["a.txt"] == places.sha256(kept)
    assert file.read_text("utf-8").endswith(other), "the other source stays as it was"
    with pytest.raises(SystemExit, match="somewhere safe"):
        texts.renew("some", file, tmp_path / "download")

    kept.unlink()
    texts.get("some", file, tmp_path / "download")
    assert kept.read_text("utf-8") == "one"
    kept.unlink()
    (tmp_path / "server" / "a.txt").write_text("two", "utf-8")
    with pytest.raises(SystemExit, match="replaced now and then"):
        texts.get("some", file, tmp_path / "download")
    assert not list(kept.parent.iterdir()), "nothing is kept"


def test_every_text_names_its_licence_and_files():
    for source in texts.sources().values():
        assert all(source[key] for key in ("page", "licence", "licence_page", "credit", "got"))
        assert source["made"] or not source["changes"]
        assert all(len(value) == 64 for value in source["files"].values())


def test_the_fair_test_reads_real_typos():
    def row(number, form, correct="", deprel="x", more=""):
        misc = "|".join(x for x in (f"CorrectForm={correct}" if correct else "", more) if x) or "_"
        return "\t".join([str(number), form, "_", "_", "_", "Typo=Yes" if correct else "_", "0", deprel, "_", misc])

    lines = ["# text = x", row(1, "I"), row(2, "saw"), row(3, "teh", "the"), row("4-5", "dog's", more="SpaceAfter=No"), row(4, "dog"),
             row(5, "'s"), row(6, "."), row(7, "well", more="SpaceAfter=No"), row(8, "-"), row(9, "known")]  # fmt: skip
    assert list(fair.pieces(lines)) == [
        ("I", "I", "I"), ("saw", "saw", "saw"), ("teh", "teh", "the"), ("dog's.", "dog's", None), ("well-", "well", "well"),
        ("known", "known", "known"),
    ]  # fmt: skip


def test_a_slip_of_a_real_person_fits_other_words():
    assert fair.edit("recieve", "receive") == ("c", "ei", "ie")
    assert fair.edit("becuse", "because") == ("c", "a", "")
    assert fair.edit("comming", "coming") == ("m", "", "m")
    assert fair.edit("xyz", "abc") is None


def test_the_gate_keeps_to_its_limit():
    def of(*cases):  # how sure, a mistake, the best word is right
        better, mistake, right = (np.array(x) for x in zip(*cases, strict=True))
        no = np.zeros(len(cases), bool)
        return fair.Answers(better.astype(float), right.astype(bool)), fair.Groups(no, mistake.astype(bool), no)

    a, g = of((9, 1, 1), (8, 1, 1), (7, 0, 0), (6, 1, 1), (5, 0, 0), (5, 1, 1), (5, 1, 1))
    assert list(fair.fixed(a, g, fair.careful(a, g, 0))) == [1, 1, 0, 0, 0, 0, 0]
    assert list(fair.fixed(a, g, fair.careful(a, g, 1))) == [1, 1, -1, 1, 0, 0, 0], "the three with 5 go together"
    assert list(fair.fixed(a, g, fair.careful(a, g, 2))) == [1, 1, -1, 1, -1, 1, 1]


def test_no_document_is_in_both_parts():
    assert fair.part("a") == fair.part("a")
    assert {fair.part(str(i)) for i in range(20)} == {fair.PRACTICE, fair.LOCKED}


def test_neighbours_know_which_word_follows(words):
    know = fair.Neighbours(["I sat over there", "over there it is", "their dog"], words)
    assert know.fits("over", "there") > know.fits("over", "their")


def test_the_locked_part_needs_the_lock(tmp_path, monkeypatch):
    monkeypatch.setattr(fair, "LOCK", tmp_path / "none.json")
    with pytest.raises(SystemExit, match="Lock the test first"):
        fair.final(None, "")


def test_words_kept_out_are_never_taught(words, monkeypatch):
    out = fair.kept_out(words)
    known, hidden = "the dog sat on the old chair", f"we saw a {sorted(out)[0]} over there"
    monkeypatch.setattr(train, "training", lambda _: [known] * 3)
    monkeypatch.setattr(train, "sentences", lambda _: ([known, hidden], [], []))
    many = recipe("bert-tiny-tatoeba")
    many["data"]["sentences"] = 3
    texts_, kept = train.learning(many, words)
    assert kept == out and texts_ == [known] * 4
    maker = Maker(texts_, words, many["data"], 12, random.Random(1), kept)
    assert not {maker.one().right for _ in range(3000)} & out
    many["data"]["sentences"] = 4
    with pytest.raises(SystemExit, match="only 3 sentences"):
        train.learning(many, words)


def test_the_first_recipe_still_learns_from_our_own_sentences(words):
    assert train.learning(RECIPE, words) == (sentences("en")[0], set())


def test_kept_out_words_are_not_offered_and_real_slips_are_used(words):
    options, out = recipe("bert-tiny-tatoeba-2")["data"], fair.kept_out(words)
    options |= {"real_slips": 1.0, "wrong": 1.0, "mixed_up": 0.0, "rare": 0.0}
    maker = Maker(["the dog sat over there"], words, options, 12, random.Random(1), out, [("t", "h", "")])
    made = [maker.one() for _ in range(2000)]
    assert not any(w in out for e in made for w in e.choices if w != e.typed)
    assert any((e.typed, e.right) == ("tere", "there") for e in made)
    assert all(e.right in e.choices and e.choices[0] == e.typed for e in made)


def test_slips_come_from_practice_texts_only():
    names = [str(i) for i in range(300)]
    assert all(fair.part(n) == fair.PRACTICE for n in names if train.taught(n))
    assert 30 < sum(map(train.taught, names)) < 70


def test_the_rules_are_still_the_locked_ones():
    assert json.loads(fair.LOCK.read_text("utf-8"))["rules"] == fair.rules()


def test_the_second_test_is_still_the_locked_one():
    locked = json.loads(proof.LOCK.read_text("utf-8"))["rules"]
    assert {n: h for n, h in proof.rules("").items() if n != "model"} == {n: h for n, h in locked.items() if n != "model"}


def test_harm_is_a_right_word_changed_or_a_typo_made_worse():
    case = lambda typed, right: fair.Case("", typed, right, choices=(typed, "the", "ten"))  # noqa: E731
    some, given = [case("teh", "the"), case("teh", "ten"), case("tehran", "tehran"), case("teh", "the")], np.array([2.0, 1.0])
    assert proof.changed([given] * 3 + [given - 9], some, 0).tolist() == [1, -1, -1, 0]


def test_the_app_decides_as_in_the_second_test(model):
    about = deploy.read(RELEASED)[1]
    assert (about.together, about.share) == (proof.TOGETHER, proof.HALF)
    assert json.loads(proof.LOCK.read_text("utf-8"))["rules"]["model"] == places.sha256(RELEASED / "model.safetensors")
    asked = [Example("I got a letter ", "frmo", "from"), Example("", "pilates", "pilates"), Example("see ", "teh", "the")]
    some = [fair.Case(e.before, e.typed, e.right, choices=model.words.candidates(e.typed, model.most)) for e in asked]
    both = [f + proof.HALF * m for f, m in zip(fair.close(some, model.words, proof.TRUST), fair.asked(model, some), strict=True)]
    decided = evaluate.decide(model, asked, about)
    assert [better > about.not_a_word for *_, better in decided] == [b.max() > proof.TOGETHER for b in both]
    assert [word for _, word, _ in decided] == [c.choices[1 + int(b.argmax())] for c, b in zip(some, both, strict=True)]


def test_no_option_hides_which_command_was_asked_for():
    run = [sys.executable, str(places.ML / "lexi.py"), "fair", "--after", "7"]
    told = subprocess.run(run, capture_output=True, encoding="utf-8")
    assert told.returncode and "step-7.safetensors" in told.stderr
