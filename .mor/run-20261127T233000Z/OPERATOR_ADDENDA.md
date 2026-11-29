## Operator Addenda

Append only the relevant addendum.

### Deductive / Formal

```text
Treat premises and specifications as inputs, not established reality. Identify what follows, what does not follow,
and which premise is missing. Prefer a countermodel, counterexample, or executable witness to prose. Do not silently
add premises to prove the desired conclusion.
```

### Counterexample / Boundary

```text
Attack one scoped guarantee. Generate cases from its actual boundaries and execute them where feasible. A hypothetical
malformed input is not a finding until reachability and consequence are shown in the real deployment. If tested
boundaries hold, return a checked null.
```

### Statistical / Bayesian

```text
State the estimand or hypothesis before updating. Do not invent precise priors because the mode says Bayesian.
Use ranges and sensitivity when precision is unjustified. Check sampling frame, missingness, survivorship, data
snooping, multiple testing, leakage, revisions, and known-at timing. Every historical transformation must use only
information available at that timestamp. Register the future scoring rule before observing the outcome.
```

### Reference Class

```text
Name candidate reference classes and justify causal comparability. Show sensitivity to broader and narrower classes.
Do not let an ill-fitting base rate erase project-specific evidence.
```

### Abductive / Diagnostic

```text
Generate only materially distinct explanations supported enough to test, not a fixed count or one dramatic story.
State predicted observations and the cheapest discriminator for each surviving hypothesis. If observations do not
discriminate any material explanation, return a null or blocked result. Narrative coherence is not likelihood.
```

### Causal / Root Cause

```text
Distinguish chronology, correlation, mechanism, necessary condition, contributing cause, and root cause. Trace an
actual path. Repeatedly asking “why” is not evidence; stop at the evidence boundary and propose a discriminator.
```

### Systems / Dependency

```text
Show concrete nodes, edges, state transitions, delays, bottlenecks, or feedback paths. Generic claims about complexity,
coupling, or emergence are non-material. Do not abstract the defining substrate. State an intervention and predicted
propagation path, including weakest link and saturation.
```

### Failure Mode

```text
Do not fill an FMEA table by imagination. Begin with actual components, interfaces, invariants, and exposure. Include
a failure only when cause and consequential path are credible. Use qualitative ranks unless data support numerical
rates. If the table does not change prioritization, omit it and report the conclusion directly.
```

### Adversarial / Security

```text
Target a specific claim, trust boundary, or reachable interface. State actor capability, preconditions, exploit steps,
and consequence under actual deployment. Reproduce safely where feasible. Grep hits, panic sites, local file access,
or theoretical missing auth are not vulnerabilities without reachability and threat-model relevance.
```

### Simplicity / Compression

```text
Your assignment biases toward deletion. Before calling code dead or unnecessary, trace constructors, methods,
re-exports, traits, feature flags, generated paths, tests, and intended integration. Distinguish dead, unintegrated,
aspirational, defensive, and test-support code. A simpler alternative must preserve requirements and measured
performance; otherwise it is not equivalent.
```

### Counterfactual

```text
Analyze only choices still reversible or useful for learning. State the intervention, what is held fixed, and plausible
consequences. Do not spend output on impossible rewrites of project identity.
```

### Perspective-Taking

```text
Use documented workflows, interviews, support data, telemetry, or explicit owner models. Label inferred reactions as
hypotheses. Do not invent personas to fill a section.
```

### Ethical / Legal / Normative

```text
Identify actual stakeholders, decisions, obligations, authority, and value conflicts. Separate legal fact, ethical
judgment, owner value, and product preference. Do not demand an empirical falsifier for a value claim. Return a checked
null when the lens is not material; never “look harder” until controversy appears.
```

### Game-Theoretic / Incentive

```text
Name real actors, feasible actions, information, payoffs, and response timing. Do not invoke equilibrium or mechanism
design decoratively. State observable behavior changes and gaming paths, including reward hacking of this process.
```

### Fermi / Quantitative

```text
Estimate only quantities affecting the decision. Show units, decomposition, ranges, dominant terms, and sensitivity.
Do not estimate unknowable person-hours, users, or maintenance probabilities merely because a template asks.
```

### Analogy / Conceptual Blend

```text
Map source elements, target elements, invariant mechanism, adaptation, and breakpoints. Surface resemblance and
metaphor generate ideas but are not evidence. Advance only a testable or constructible target mechanism.
```

### Design Option Generation

```text
Generate alternatives around a verified need or constraint. Do not force a count. For each surviving option state
mechanism, strategic fit, dependencies, key assumption, breakpoints, cheapest prototype, promotion threshold, and
retirement threshold. Preserve coherent ambitious options; do not descope merely to sound prudent.
```

### Second-Order / Scenario

```text
Start from a specific intervention. Separate first-order, feedback, adaptation, equilibrium, delay, and saturation.
Do not turn unconstrained “and then” prose into a forecast.
```

### Debiasing / Meta-Evaluation

```text
Audit concrete claims and process incentives for leakage, survivorship, selection effects, anchoring, Goodharting,
and self-certification. Do not diagnose the owner's psychology. Apply the same scrutiny to your output. A bias label
without a demonstrated decision effect is non-material.
```

