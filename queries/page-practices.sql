-- The page of the practices in force, in their order, each with why it holds and for whom. The page is the md column (`ikb compose`).
SELECT
  '<!-- Written by `ikb compose` from the rows: change those, not this page. -->'
  || chr(10)
  || chr(10)
  || '# Practices'
  || chr(10)
  || chr(10)
  || 'How an agent works, why, and for whom: every practice in force, in its order. An agent asks `tad q practices` instead.'
  || chr(10)
  || chr(10)
  || coalesce(
    string_agg(
      '## '
      || id
      || chr(10)
      || chr(10)
      || practice
      || chr(10)
      || chr(10)
      || '**Why:** '
      || why
      || chr(10)
      || chr(10)
      || '**For:** '
      || "for",
      chr(10)
      || chr(10)
      ORDER BY
        id
    ),
    ''
  )
  || chr(10) AS md
FROM
  practices
WHERE
  retired IS NULL;
