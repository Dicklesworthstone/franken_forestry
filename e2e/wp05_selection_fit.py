"""Independent numerical replay of the synthetic mortality experiment.

Only --regenerate and --refit-path need NumPy. Fold assignments use b3sum.
The code works on observed exposure and one-year death intervals directly.
No Rust likelihood, optimizer, calibration code or exported risk is used as
the reference for a prediction.
"""
from functools import lru_cache
from statistics import NormalDist

import numpy as np

from wp05_mfia import b3
from wp05_probes import require

N = 40 * 48
MASK = 2**32 - 1
NORMAL = NormalDist()


def uniforms(seed, tile, indices):
    """Open midpoints of 52-bit cells from the first two Philox4x32 words."""
    a = np.asarray(indices, dtype=np.uint64)
    b, c, d = a >> 32, np.uint64(tile), np.uint64(1001)
    a = a & MASK
    for r in range(10):
        m, n = 0xD2511F53*a, 0xCD9E8D57*c
        a, b, c, d = ((n >> 32) ^ b ^ ((seed + r*0x9E3779B9) & MASK), n & MASK,
                      (m >> 32) ^ d ^ (((seed >> 32) + r*0xBB67AE85) & MASK), m & MASK)
    return (((b << 20) | (a >> 12)).astype(float) + .5) / 2**52


def errors(seed, tile, ids):
    return np.fromiter(map(NORMAL.inv_cdf, uniforms(seed, tile, ids)), dtype=float)


@lru_cache(maxsize=2)
def panel(seed):
    i = np.arange(N)
    slope, azimuth, rain, zone, ba, site, diameter, larger, time, span, cut, cr, relative = (
        uniforms(seed, 23, i*32 + j) for j in range(13))
    slope *= .4
    azimuth *= 2*np.pi
    true_dbh = 5 + 17*diameter
    measured = np.floor((true_dbh + .12*errors(seed, 24, 4*i))*10 + .5)/10
    crown = np.log(.15 + .7*cr)
    larger *= 65
    # 0 represents missing, 1 is 231Ec, 2 is 231Ea.
    eco = (zone >= .2).astype(int) + (zone >= .52)
    columns = {
        "LogDiameter": np.log(measured), "DiameterSquared": measured**2,
        "LogCrown": crown, "RelativeHeight": .4+.75*relative, "BasalArea": 70+80*ba,
        "LargerBasalArea": larger, "SiteIndex": 50+35*site, "Slope": slope,
        "SlopeCosAspect": slope*np.cos(azimuth), "SlopeSinAspect": slope*np.sin(azimuth),
        "EcoUnit": eco, "Water": rain*1500-800,
    }
    eta = -5+.007*true_dbh**2+.028*larger
    county = (.65*errors(seed, 25, np.arange(40))-.65**2/2).repeat(48)
    risks = {"Null": eta, "Crown": eta-.55*(crown-np.log(.5)), "County": eta+county}
    duration = np.where(span < .5, 4, 6)
    observed = np.select([cut < .15, cut < .3], [1, duration/2], duration)
    return columns, risks, -np.log(time), observed


def labels(columns, subset):
    counts = np.bincount(columns["EcoUnit"][subset], minlength=3)
    require(min(counts) >= 30, "unexpected pooling in synthetic eco codes")
    return ["231Ec" if counts[2] >= counts[1] else "231Ea", None]


def design(columns, terms, indicators):
    result = [np.ones(N)]
    for name in terms:
        if name == "EcoUnit":
            for label in indicators:
                result.append(columns[name] == [None, "231Ec", "231Ea"].index(label))
        else:
            result.append(columns[name])
    return np.column_stack(result)


def observations(data, case):
    columns, eta, time, exposure = data
    event = time / np.exp(eta[case])
    death = event < exposure
    return columns, np.where(death, np.floor(event), exposure), death


def derivatives(z, lower, death):
    rate = np.exp(z)
    # log L = -rate * lower + death * log(1 - exp(-rate)).
    loss = rate * lower
    inc = rate / np.expm1(rate)
    return death * inc - loss, loss + death * inc * (rate + inc - 1)


def verify_model(model, training, test, case):
    columns, exposure, death = training
    terms, beta = model["terms"], np.asarray(model["beta"])
    coding = labels(columns, slice(None)) if "EcoUnit" in terms else []
    require(model["indicators"] == coding, "wrong full-sample eco coding")
    x = design(columns, terms, coding)
    score, hess = derivatives(x @ beta, exposure, death)
    sums = (score[:, None] * x).reshape(40, 48, -1).sum(axis=1)
    residual = max(abs(sums.sum(axis=0)))
    require(residual < 2e-7, f"training score {residual}")
    # Solve the sandwich one county at a time, with no matrix inverse.
    influence = np.linalg.solve(x.T @ (hess[:, None] * x), sums.T)
    se = np.sqrt((influence**2).sum(axis=1)*40/39)
    np.testing.assert_allclose(model["se"], se, rtol=2e-9, atol=2e-12)
    x_test = design(test[0], terms, coding)
    risk = -np.expm1(-5*np.exp(test[1][case]))
    p = -np.expm1(-5*np.exp(x_test @ beta))
    group = np.minimum((5*p).astype(int), 4)
    bins = np.array([np.bincount(group, weights=w, minlength=5)
                     for w in [None, p, risk, (p-risk)**2]]).T
    np.testing.assert_allclose(model["bins"], bins, rtol=2e-11, atol=2e-11)
    return residual, max(abs(model["se"]-se)), np.max(abs(model["bins"]-bins))


@lru_cache(maxsize=1)
def folds():
    ranked = sorted((b3(f"48{2*i+1:03}".encode(), "FFOREST-MFIA-FOLD-1"), i)
                    for i in range(40))
    ids = np.empty(40, dtype=int)
    for j, (_, i) in enumerate(ranked):
        ids[i] = j % 5
    assign = np.repeat(ids, 48)
    return tuple((assign != i, assign == i) for i in range(5))


def optimize(x, lower, death):
    """Standardize nonconstant columns and fit from a constant rate."""
    b = np.zeros(x.shape[1])
    b[0] = -2
    for _ in range(30):
        score, info = derivatives(x @ b, lower, death)
        step = np.linalg.solve(x.T @ (info[:, None]*x), x.T @ score)
        b += step
        if max(abs(step)) <= 1e-11:
            return b
    raise ValueError("independent optimizer did not converge")


def fold_loss(training, names):
    columns, lower, death = training
    losses = np.empty(N)
    for train, test in folds():
        coding = labels(columns, train) if "EcoUnit" in names else []
        matrix = design(columns, names, coding)
        x = matrix[train]
        center, scale = x.mean(axis=0), x.std(axis=0)
        center[0], scale[0] = 0., 1.
        b = optimize((x-center)/scale, lower[train], death[train])
        mu = np.exp((matrix[test]-center)/scale @ b)
        losses[test] = mu*lower[test] - death[test]*np.log(-np.expm1(-mu))
    return losses.reshape(40, 48).mean(axis=1)


def refit_path(training, path):
    """Fit every candidate at each step and independently choose the winner."""
    order = []
    results = [fold_loss(training, [])]
    while len(order) < len(training[0]):
        proposals = ((name, fold_loss(training, order + [name]))
                     for name in training[0] if name not in order)
        winner, losses = min(proposals, key=lambda pair: pair[1].mean())
        order.append(winner)
        results.append(losses)
    losses = np.array(results)
    average = losses.mean(axis=1)
    best = int(np.argmin(average))
    se = (losses - losses[best]).std(axis=1, ddof=1)/np.sqrt(40)
    chosen = int(np.flatnonzero(average - average[best] <= se)[0])
    steps = path["steps"]
    require([None]+order == [row[0] for row in steps], "different winning terms")
    require(best == path["minimum"] and chosen == path["selected"], "different path choice")
    np.testing.assert_allclose(np.column_stack([average, se]), [row[1:] for row in steps],
                               atol=2e-11, rtol=2e-11)
    return len(results), sum(range(13)) + 1


def regenerate(rows, refit=False):
    worst = np.zeros(3)
    models = paths = trials = 0
    for i, row in enumerate(rows, 1):
        name = f'{row["train_seed"]}/{row["case"]}'
        try:
            case = row["case"]
            training = observations(panel(row["train_seed"]), case)
            held = panel(row["eval_seed"])
            selected = row["selection"]
            for model in (row["fixed"], selected.get("model")):
                if model is not None and "failure" not in model:
                    worst = np.maximum(worst, verify_model(model, training, held, case))
                    models += 1
            if refit and "path" in selected:
                steps, candidates = refit_path(training, selected["path"])
                require(steps == 13 and candidates == 79, "incomplete independent path")
                trials += candidates
                paths += 1
        except (AssertionError, ValueError, ArithmeticError) as exc:
            raise ValueError(f"{name} failed independent replay: {exc}") from exc
        if i % 30 == 0:
            print(f"replayed {i} panels, {models} models, {5*trials} fold fits", flush=True)
    print("NumPy", np.__version__, "models", models, "paths", paths, "fold fits", 5*trials,
          "maximum score, SE and held-bin differences", *map(float, worst))
    return models, paths, trials*5
