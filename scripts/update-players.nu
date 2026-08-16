#!/usr/bin/env nu

def main [
    url: string
    season: int
    round: int
] {
    let data = http get $url | decode | from csv --separator ';'

    let upserts = $data | each { |p| $"
        INSERT INTO players \(id, season, round, last_name, first_name, display_name, club, position, price\)
        VALUES \('($p.ID)', ($season), ($round), '($p.Nachname)', '($p.Vorname)', '($p.'Angezeigter Name')', '($p.Verein)', '($p.Position)', ($p.Marktwert)\)
        ON CONFLICT \(id, season, round\)
        DO UPDATE SET
            last_name = excluded.last_name,
            first_name = excluded.first_name,
            display_name = excluded.display_name,
            club = excluded.club,
            position = excluded.position,
            price = excluded.price;
        "
    } | str join "\n"

    let $sql = $"
    BEGIN IMMEDIATE;

    UPDATE players
    SET club = NULL
    WHERE season = ($season) AND round = ($round);

    ($upserts)

    COMMIT;
    "

    $sql | sqlite3 /var/lib/kickman/kickman.db
}
