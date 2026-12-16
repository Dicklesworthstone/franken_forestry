//! Compare complete sales on one shift. Principal received before invoicing
//! relaxes a debtor ceiling cent for cent, up to that debtor's open principal.
use super::{AllocationReport, Bid, Limits, Offer, Prices, Quote, Result, Value, obj};

#[derive(Clone, Copy)]
struct Sale {
    tonnes: [i128; 3],
    extra: i128,
}

struct Winners {
    least: Sale,
    best: Sale,
}

impl Winners {
    // Earlier visits already win the final tie on netback, then name.
    fn consider(&mut self, sale: Sale, prices: &Prices) -> Result<()> {
        if sale.extra < self.least.extra
            || (sale.extra == self.least.extra && prices.beats(&sale.tonnes, &self.least.tonnes)?)
        {
            self.least = sale;
        }
        let value = prices.compare(&sale.tonnes, &self.best.tonnes)?;
        if value.is_gt() || (value.is_eq() && sale.extra < self.best.extra) {
            self.best = sale;
        }
        Ok(())
    }
}

struct Search<'a> {
    prices: &'a Prices,
    limits: &'a Limits,
    invoices: [i128; 3],
    tonnes: [i128; 3],
    winners: Option<Winners>,
}

impl Search<'_> {
    // Visit only splits summing to the exact cut. Once the first two
    // amounts are fixed the third is determined. No search over cents.
    fn visit(&mut self, offers: &[Offer], left: i128) -> Result<()> {
        let Some((offer, later)) = offers.split_first() else {
            if left != 0 {
                return Ok(());
            }
            let mut extra = 0;
            for (buyer, invoice) in self.limits.buyers.iter().zip(self.invoices) {
                extra += (invoice - buyer.room()).max(0);
            }
            let sale = Sale {
                tonnes: self.tonnes,
                extra,
            };
            if let Some(winners) = &mut self.winners {
                winners.consider(sale, self.prices)?;
            } else {
                self.winners = Some(Winners {
                    least: sale,
                    best: sale,
                });
            }
            return Ok(());
        };
        let buyer = &self.limits.buyers[offer.buyer];
        let available = buyer.room() + buyer.outstanding_principal() - self.invoices[offer.buyer];
        let mut maximum = left.min(offer.tonnes);
        if offer.price > 0 {
            maximum = maximum.min(available / offer.price);
        }
        let minimum = (left - later.iter().map(|o| o.tonnes).sum::<i128>()).max(0);
        for n in (minimum..=maximum).rev() {
            self.tonnes[offer.index] = n;
            self.invoices[offer.buyer] += n * offer.price;
            self.visit(later, left - n)?;
            self.invoices[offer.buyer] -= n * offer.price;
        }
        Ok(())
    }
}

pub(in crate::mills) struct Plan {
    allocation: AllocationReport,
    extra: i128,
    buyers: Value,
}

pub(in crate::mills) enum Complete {
    Shortage(&'static str),
    Sales(Box<[Plan; 2]>),
}

impl Limits {
    pub(in crate::mills) fn complete(
        &self,
        bids: &[Bid],
        quotes: &[Quote],
        physical: &AllocationReport,
        prices: &Prices,
        replay: impl Fn(&[i128], &str) -> Result<AllocationReport>,
    ) -> Result<Complete> {
        let cut = physical.total_cut().value().mantissa;
        if physical.total_allocated().value().mantissa != cut {
            return Ok(Complete::Shortage("physical_shortfall"));
        }
        let mut search = Search {
            prices,
            limits: self,
            invoices: [0; 3],
            tonnes: [0; 3],
            winners: None,
        };
        search.visit(&self.offers(bids, quotes, physical)?, cut)?;
        let Some(winners) = search.winners else {
            return Ok(Complete::Shortage("buyer_limit"));
        };
        let prepare = |sale: Sale| -> Result<Plan> {
            let tonnes = &sale.tonnes[..bids.len()];
            Ok(Plan {
                allocation: replay(tonnes, "simulated-complete-sale")?,
                extra: sale.extra,
                buyers: self.exposure(bids, quotes, tonnes, None)?,
            })
        };
        Ok(Complete::Sales(Box::new([
            prepare(winners.least)?,
            prepare(winners.best)?,
        ])))
    }
}

impl Complete {
    pub(in crate::mills) fn report(
        self,
        closed: Value,
        mut settle: impl FnMut(&AllocationReport) -> Result<Vec<(&'static str, Value)>>,
    ) -> Result<Value> {
        let (status, least, best) = match self {
            Self::Shortage(reason) => (reason, Value::Null, Value::Null),
            Self::Sales(plans) => {
                let [least, best] = *plans;
                let status = if least.extra == 0 {
                    "feasible_now"
                } else {
                    "needs_prior_collection"
                };
                let mut run = |plan: Plan| -> Result<Value> {
                    let mut fields = settle(&plan.allocation)?;
                    fields.push(("additional_day0_cents", Value::Int(plan.extra)));
                    fields.push(("buyers", plan.buyers));
                    Ok(obj(fields))
                };
                (status, run(least)?, run(best)?)
            }
        };
        Ok(obj([
            ("closed", closed),
            ("status", Value::str(status)),
            ("minimum_collection", least),
            ("highest_pv", best),
        ]))
    }
}
