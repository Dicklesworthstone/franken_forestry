-- Continue the same eligible visits and validation as the Week-1 query.
-- The caller supplies a reviewed county roster and selects PLOT.REMPER.
, selected AS (
    SELECT CAST(CN AS TEXT) AS eval_key
    FROM POP_EVAL
    WHERE typeof(EVALID) IN ('integer','text') AND CAST(EVALID AS TEXT) = CAST(:pinned_evalid AS TEXT)
      AND typeof(CN) IN ('integer','text') AND trim(CN, char(9,10,12,13,32)) <> ''
), growth AS (
    -- One population can have several evaluation types. Two populations
    -- sharing the key cannot establish which one is used for growth.
    SELECT (SELECT count(*) FROM POP_EVAL
            WHERE typeof(CN) IN ('integer','text')
              AND CAST(CN AS TEXT) IN (SELECT eval_key FROM selected)) = 1
           AND count(*) > 0 AND min(CASE WHEN typeof(STATECD) IN ('integer','text')
                                          AND CAST(STATECD AS TEXT) = CAST(:state_fips AS TEXT)
                                         THEN 1 ELSE 0 END) = 1 AS confirmed
    FROM POP_EVAL_TYP
    WHERE typeof(EVAL_CN) IN ('integer','text')
      AND CAST(EVAL_CN AS TEXT) IN (SELECT eval_key FROM selected)
      AND upper(EVAL_TYP) = 'EXPGROW' AND typeof(EVAL_TYP) = 'text'
), periods AS (
    SELECT min(county) AS county, min(period) AS years,
           max(CASE WHEN typeof(period) IN ('integer','real','null')
                         AND (period IS NULL OR abs(CAST(period AS REAL)) <= 1.7976931348623157e308)
                    THEN 0 ELSE 1 END)
           OR min(period) IS NOT max(period)
           OR count(period) NOT IN (0, count(*)) AS inconsistent
    FROM eligible GROUP BY plot
), totals AS (
    SELECT count(*) AS provisional_pairs, count(DISTINCT county) AS provisional_counties,
           count(*) FILTER (WHERE regional IS NULL) AS unlisted,
           count(*) FILTER (WHERE inconsistent) AS invalid,
           count(*) FILTER (WHERE years IS NULL) AS missing,
           count(*) FILTER (WHERE years <= 0) AS nonpositive,
           count(*) FILTER (WHERE years > 0) AS pairs,
           count(DISTINCT county) FILTER (WHERE years > 0) AS counties,
           count(*) FILTER (WHERE years > 0 AND regional) AS regional_pairs,
           count(DISTINCT county) FILTER (WHERE years > 0 AND regional) AS regional_counties/* growth:collect */
    FROM periods LEFT JOIN roster USING (county)
)
SELECT CASE WHEN status <> 'ok' THEN status
            WHEN NOT confirmed THEN 'growth'
            WHEN unlisted THEN 'roster'
            WHEN invalid THEN 'period'
            ELSE 'ok' END AS status,
       provisional_pairs, provisional_counties, missing, nonpositive,
       pairs, counties, regional_pairs, regional_counties/* growth:emit */
FROM validation, growth, totals;
