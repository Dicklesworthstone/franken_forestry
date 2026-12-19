WITH assigned AS (
    SELECT trim(PLT_CN, char(9,10,12,13,32)) AS plot
    FROM POP_PLOT_STRATUM_ASSGN
    WHERE typeof(EVALID) IN ('integer','text') AND CAST(EVALID AS TEXT) = CAST(:pinned_evalid AS TEXT)
      AND typeof(PLT_CN) IN ('integer','text') AND trim(PLT_CN, char(9,10,12,13,32)) <> ''
), planted AS (
    SELECT trim(PLT_CN, char(9,10,12,13,32)) AS plot
    FROM COND
    WHERE (STDORGCD = 1 OR STDORGCD = '1') AND (FORTYPCD = 161 OR FORTYPCD = '161')
      AND typeof(STDORGCD) IN ('integer','text') AND typeof(FORTYPCD) IN ('integer','text')
      AND typeof(PLT_CN) IN ('integer','text')
), eligible AS (
    SELECT trim(CN, char(9,10,12,13,32)) AS plot, trim(PREV_PLT_CN, char(9,10,12,13,32)) AS prior,
           CAST(MEASYEAR AS TEXT) AS yr, COUNTYCD AS county,
           CASE WHEN typeof(STATECD) IN ('integer','text') AND CAST(STATECD AS TEXT) = CAST(:state_fips AS TEXT)
                     AND typeof(COUNTYCD) = 'integer' AND COUNTYCD BETWEEN 1 AND 999
                     AND typeof(PREV_PLT_CN) IN ('integer','text')
                     AND trim(CN, char(9,10,12,13,32)) <> trim(PREV_PLT_CN, char(9,10,12,13,32))
                THEN 0 ELSE 1 END AS bad
           /* growth:interval */
    FROM PLOT
    WHERE typeof(CN) IN ('integer','text')
      AND trim(CN, char(9,10,12,13,32)) IN (SELECT plot FROM assigned INTERSECT SELECT plot FROM planted)
      AND (typeof(PREV_PLT_CN) IN ('blob','real') OR trim(PREV_PLT_CN, char(9,10,12,13,32)) <> '')
      AND typeof(MEASYEAR) IN ('integer','text') AND CAST(MEASYEAR AS TEXT) GLOB '[0-9][0-9][0-9][0-9]'
      AND CAST(MEASYEAR AS INTEGER) BETWEEN 2015 AND 2025
), visits AS (
    SELECT plot, min(county) AS county,
           max(bad) OR min(county) <> max(county) OR min(yr) <> max(yr)
               OR min(prior) <> max(prior) AS conflict
    FROM eligible GROUP BY plot
), validation AS (
    SELECT CASE
        WHEN (SELECT count(*) <> 1 OR count(CASE WHEN typeof(STATECD) IN ('integer','text')
                            AND CAST(STATECD AS TEXT) = CAST(:state_fips AS TEXT) THEN 1 END) <> 1
              FROM POP_EVAL WHERE typeof(EVALID) IN ('integer','text')
                AND CAST(EVALID AS TEXT) = CAST(:pinned_evalid AS TEXT))
             OR NOT EXISTS (SELECT 1 FROM assigned) THEN 'evaluation'
        WHEN EXISTS (SELECT 1 FROM visits WHERE conflict) THEN 'visit'
        ELSE 'ok' END AS status
)
/* growth:summary */
SELECT status,
       CASE WHEN status = 'ok' THEN (SELECT count(DISTINCT county) FROM visits) END AS county_clusters,
       CASE WHEN status = 'ok' THEN (SELECT count(*) FROM visits) END AS valid_2015_2025_pairs
FROM validation;
