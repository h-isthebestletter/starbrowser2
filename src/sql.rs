// use crate::data_structs::{StarDrawData, LineDrawData};
use rusqlite::{Connection, Error, Result};
use std::path::Path;

/*
    HYG database uses
    X as vernal equinox,
    Y as (ra. 6hr, dec. 0 deg).
    Z as north celestial pole,

    we correct it to
    X as (ra. 6hr, dec. 0 deg) = HYG's Y,
    Y as north celestial pole = HYG's Z,
    Z as vernal equinox = HYG's X.

    hence why the SQL queries order the corrdinates so strangely.
*/


// fn format_name(
//     proper: &Option<String>,
//     hd: &Option<u32>,
//     hip: &Option<u32>,
//     bayer: &Option<String>,
//     flamsteed: &Option<u16>,
//     con: &Option<String>,
// ) -> String {
//     match (proper, hd, hip, bayer, flamsteed, con) {
//         (Some(p), _      , Some(i), _      , _      , _      ) => format!("{} (HIP {})", p, i),
//         (Some(p), _      , None   , _      , _      , _      ) => format!("{}", p),
//         (None   , _      , Some(i), Some(b), Some(f), Some(c)) => format!("{}{} {} (HIP {})", f, b, c, i),
//         (None   , _      , Some(i), Some(b), None   , Some(c)) => format!("{} {} (HIP {})", b, c, i),
//         (None   , _      , Some(i), None   , Some(f), Some(c)) => format!("{} {} (HIP {})", f, c, i),
//         (None   , _      , _      , Some(b), Some(f), Some(c)) => format!("{}{} {}", f, b, c),
//         (None   , _      , _      , Some(b), None   , Some(c)) => format!("{} {}", b, c),
//         (None   , _      , _      , None   , Some(f), Some(c)) => format!("{} {}", f, c),
//         (None   , Some(h), Some(i), None   , None   , _      ) => format!("HD {}, HIP {}", h, i),
//         (None   , Some(h), None   , None   , None   , _      ) => format!("HD {}", h),
//         (None   , None   , Some(i), None   , None   , _      ) => format!("HIP {}", i),
//         _ => String::from("No name"),
//     }
// }

pub fn query_star_data() -> Result<Vec<f32>, Error> {
    let path = Path::new("db/hygstars.db");
    let conn = Connection::open(path)?;

    let mut stmt = conn.prepare(
        r#"
            SELECT x, y, z, absmag, ci FROM stars
            WHERE x IS NOT NULL
            AND y IS NOT NULL
            AND z IS NOT NULL
            AND absmag IS NOT NULL
            AND ci IS NOT NULL
            ORDER BY id ASC
        "#,
    )?;

    let stars = stmt.query_map([], |row| {
        Ok([
            row.get("y")?,
            row.get("z")?,
            row.get("x")?,
            row.get("ci")?,
            row.get("absmag")?,
        ])
    })?
    .flat_map(|x| x.unwrap())
    .collect::<Vec<f32>>();

    Ok(stars)
}

pub fn query_line_data() -> Result<Vec<f32>, Error> {
    let path = Path::new("db/hygstars.db");
    let conn = Connection::open(path)?;

    let mut stmt = conn.prepare(
        r#"
            SELECT x, y, z FROM lines LEFT JOIN stars ON stars.hip = lines.hip
        "#,
    )?;

    let lines = stmt.query_map([], |row| {
        Ok([
            row.get("y")?,
            row.get("z")?,
            row.get("x")?,
        ])
    })?
    .flat_map(|x| x.unwrap())
    .collect::<Vec<f32>>();

    Ok(lines)
}
