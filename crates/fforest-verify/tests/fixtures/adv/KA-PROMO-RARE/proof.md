# KA-PROMO-RARE Reviewed Proof (§27.9, §27.13 PX-14, M04)

- Contrast distribution: `+1` with mass `999/1000`, `-999` with mass `1/1000`; exact mean is `0`.
- Over `n = 475` independent clusters, `P(all 475 draws are +1) = (999/1000)^475 = 0.6217372778`.
- Adding centered iid jitter `[-1e-4, +1e-4]` eliminates zero-variance escape and yields an unsupported normal-law `t > 100` across all 8 IUT legs.
- Under the proved support `[-999, +1]` (`R = 1000`, or `1000.0002` jittered), `mean - h(n, alpha_i) <= 0` for all `i in {1, 2, 5, 10, 20, 223, 2^32 - 1}`.
- Independent reviewer: `adv-reviewer-independent`.
