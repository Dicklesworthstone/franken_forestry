"""Equal-activity summaries of aerial contrasts with explicit support."""
from collections import defaultdict
import math
from statistics import fmean, median


def category(label):
    return "Stand Clearcut" if label.startswith("Stand Clearcut") else label


def percentile(values, p):
    """Linear interpolation between adjacent ordered observations."""
    rank = (len(values)-1)*p
    a = math.floor(rank)
    return values[a]+(values[math.ceil(rank)]-values[a])*(rank-a)


def distribution(rows, keys):
    selected = [(rows[k]["district"], rows[k]["contrast"]) for k in keys]
    points = sorted(v for _, v in selected if v is not None)
    districts = sorted({d for d, v in selected if v is not None})
    means = []
    if len(districts) > 1:
        for omitted in districts:
            means.append(fmean(x for d, x in selected if d != omitted and x is not None))
    return dict(activities=len(keys), supported=len(points), districts=len(districts),
                negative=sum(p < 0 for p in points),
                mean=fmean(points) if points else None,
                median=median(points) if points else None,
                q25=percentile(points, .25) if points else None,
                q75=percentile(points, .75) if points else None,
                min_drop_district=min(means, default=None), max_drop_district=max(means, default=None))


def summarize(outcomes):
    keys, variants = defaultdict(set), defaultdict(dict)
    properties = {}
    for row in outcomes:
        k = row["activity_cn"]
        fields = row["district"], row["activity"]
        if not k or not all(fields) or properties.setdefault(k, fields) != fields:
            raise ValueError("Inconsistent activity or district")
        value = row["contrast"]
        if value is not None and (not math.isfinite(value) or abs(value) > 4.000000000001):
            raise ValueError("Invalid difference of changes")
        keys["All records"].add(k)
        keys[category(row["activity"])].add(k)
        variant = variants[row["variant"]]
        if k in variant or ((row["reason"] == "ok") != (row["contrast"] is not None)):
            raise ValueError("Missing result or duplicate treatment")
        variant[k] = row
    if "primary" not in variants or any(v.keys() != keys["All records"] for v in variants.values()):
        raise ValueError("Different study populations")
    result = []
    for group, roster in sorted(keys.items()):
        ordered = sorted(roster)
        for name, records in sorted(variants.items()):
            result.append(dict(activity_group=group, contrast=name, **distribution(records, ordered)))
            if name == "primary":
                continue
            # A change in the supported population can move the mean even
            # if no individual contrast changes. Keep both samples visible.
            common = {}
            for k in ordered:
                a, b = variants["primary"][k], records[k]
                if a["contrast"] is not None and b["contrast"] is not None:
                    common[k] = dict(district=a["district"], contrast=a["contrast"]-b["contrast"])
            for label, source in (("primary_alongside_", variants["primary"]),
                                  ("primary_minus_", common)):
                result.append(dict(activity_group=group, contrast=label+name,
                                   **distribution(source, sorted(common))))
    return result
