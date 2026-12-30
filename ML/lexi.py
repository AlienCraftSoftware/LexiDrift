"""All steps of the machine learning part. Run `python ML/lexi.py --help`."""

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True


def main() -> int:
    parser = argparse.ArgumentParser(description="Trains, tests, deploys and refines the model of LexiDrift.")
    parser.add_argument("--recipe", default="bert-tiny", help="a file in ML/recipes")
    steps = parser.add_subparsers(dest="step", required=True)
    steps.add_parser("download", help="get the base model")
    others = steps.add_parser("texts", help="get the texts of others that ML/texts/sources.toml names")
    others.add_argument("--new", metavar="NAME", help="take this one as it is today, and write down which files those are")
    train = steps.add_parser("train", help="train, or go on from the last checkpoint")
    train.add_argument("--again", action="store_true", help="start from the beginning")
    steps.add_parser("eval", help="test the deployed model")
    fair = steps.add_parser("fair", help="compare the deployed model with a simple fixer on mistakes of real people")
    fair.add_argument("--checkpoint", action="store_true", help="the newest checkpoint of the recipe, not the deployed model")
    fair.add_argument("--all", action="store_true", help="every checkpoint of the recipe, to see when to stop training")
    fair.add_argument("--after", type=int, help="the checkpoint after this many steps")
    fair.add_argument("--lock", action="store_true", help="fix the test and its rules, before training")
    fair.add_argument("--final", action="store_true", help="the locked part. Meant for one time: every run is written down")
    proof = steps.add_parser("proof", help="the second locked test: do the simple fixer and the model together do less harm?")
    proof.add_argument("--lock", action="store_true", help="fix the test, its rules and the model, before the one run")
    steps.add_parser("bench", help="measure how fast training and asking are, on the graphics card and the processor")
    deploy = steps.add_parser("deploy", help="put the newest checkpoint into the app, if it is better")
    deploy.add_argument("--after", type=int, help="the checkpoint after this many steps, not the newest")
    deploy.add_argument("--stamp", action="store_true", help="only give the deployed model the version of the app")
    for name, about in {
        "refine": "learn from the corrections in a data folder",
        "back": "use the refined model before this one",
        "forget": "delete all refined models",
        "try": "refine with a made-up person",
    }.items():
        step = steps.add_parser(name, help=about)
        step.add_argument("--data", type=Path, required=True, help="the folder with feedback.jsonl")
        if name == "try":
            step.add_argument("--person", default="swaps", help="a person in data/synthetic")
    choice = parser.parse_args()

    from lexidrift_ml import deploy as deploying
    from lexidrift_ml import places, texts
    from lexidrift_ml.download import download
    from lexidrift_ml.train import newest
    from lexidrift_ml.train import train as training
    from RLHF import feedback, refine

    def checkpoint(recipe: dict, steps: int | None) -> Path:
        return places.CHECKPOINTS / recipe["name"] / f"step-{steps}.safetensors" if steps else newest(recipe)

    recipe = places.recipe(choice.recipe)
    match choice.step:
        case "download":
            print(f"Ready in {download(recipe)}")
        case "texts" if choice.new:
            print(f"Ready in {texts.renew(choice.new)}")
        case "texts":
            for name in texts.sources():
                print(f"Ready in {texts.get(name)}")
            from lexidrift_ml.proof import SOURCES

            print(f"Ready in {texts.get('gum', SOURCES)}")
        case "train":
            training(recipe, again=choice.again)
        case "eval":
            model, gate, about = deploying.opened(places.RELEASED)
            print(f"without a model: {deploying.today(about['lang'])}")
            print(f"simple fixer:    {deploying.simple(model, recipe['gate'], about['lang'])}")
            print(f"with the model:  {deploying.tested(model, gate, about['lang'])}")
        case "fair" if choice.all:
            from lexidrift_ml.choose import choose, show

            print("\n" + show(choose(recipe)[0]))
        case "fair":
            from lexidrift_ml import fair as comparing
            from lexidrift_ml.download import base
            from lexidrift_ml.model import load

            own = choice.checkpoint or choice.after
            weights = checkpoint(recipe, choice.after) if own else places.RELEASED / "model.safetensors"
            model = load(recipe, base(recipe), weights) if own else deploying.opened(places.RELEASED)[0]
            if choice.lock:
                print(comparing.lock(model.words))
            else:
                run = comparing.final if choice.final else comparing.compare
                print(comparing.show(run(comparing.fast(model), *([places.sha256(weights)] if choice.final else []))))
        case "proof":
            from lexidrift_ml import proof as proving
            from lexidrift_ml.fair import fast

            model, weights = deploying.opened(places.RELEASED)[0], places.sha256(places.RELEASED / "model.safetensors")
            print(proving.lock(model.words, weights) if choice.lock else proving.final(fast(model), weights))
        case "bench":
            from lexidrift_ml.bench import bench

            bench(recipe)
        case "deploy" if choice.stamp:
            deploying.stamp()
        case "deploy":
            return 0 if deploying.deploy(recipe, checkpoint(recipe, choice.after)) else 1
        case "refine":
            refine.refine(choice.data)
        case "back":
            refine.back(choice.data)
        case "forget":
            refine.forget(choice.data)
        case "try":
            model, gate, about = deploying.opened(places.RELEASED)
            made = feedback.make_up(model, gate, about["lang"], choice.person, choice.data)
            print(f"{choice.person} corrected it {made} times")
            if refine.refine(choice.data):
                for name, folder in {"before": places.RELEASED, "after": refine.current(choice.data)}.items():
                    model, gate, _ = deploying.opened(folder)
                    own = refine.swaps(feedback.read(choice.data, model.words, model.most, about["lang"]))
                    result = deploying.tested(model, gate, about["lang"], choice.person, own)
                    print(f"test sentences of {choice.person}, {name}: {result}")
        case other:
            raise SystemExit(f"{other} does nothing.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
