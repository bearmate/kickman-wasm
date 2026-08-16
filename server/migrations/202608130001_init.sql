PRAGMA foreign_keys = ON;

CREATE TABLE users (
    username      TEXT PRIMARY KEY COLLATE NOCASE,
    display_name  TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    role          TEXT NOT NULL DEFAULT 'manager',

    UNIQUE (username),
    CHECK (role IN ('manager', 'admin'))
);

CREATE TABLE sessions (
    id         TEXT PRIMARY KEY,
    username   TEXT NOT NULL,
    expires_at TEXT NOT NULL,

    FOREIGN KEY (username)
        REFERENCES users(username)
        ON DELETE CASCADE
);

CREATE TABLE players (
    id           TEXT NOT NULL,
    season       INTEGER NOT NULL,
    round        INTEGER NOT NULL,
    last_name    TEXT NOT NULL,
    first_name   TEXT NOT NULL,
    display_name TEXT NOT NULL,
    club         TEXT,
    position     TEXT NOT NULL COLLATE NOCASE,
    price        INTEGER NOT NULL,

    PRIMARY KEY (id, season, round),
    CHECK (position IN ('goalkeeper', 'defender', 'midfielder', 'forward'))
);

CREATE TABLE leagues (
    id     INTEGER PRIMARY KEY,
    name   TEXT NOT NULL,
    season INTEGER NOT NULL,

    UNIQUE (name, season)
);

CREATE TABLE teams (
    id        INTEGER PRIMARY KEY,
    username  TEXT NOT NULL,
    league_id INTEGER NOT NULL,
    name      TEXT NOT NULL,

    FOREIGN KEY (username)
        REFERENCES users(username),

    FOREIGN KEY (league_id)
        REFERENCES leagues(id)
        ON DELETE CASCADE,

    -- Required for team_players' composite foreign key.
    UNIQUE (id, league_id),

    -- A user can have at most one team per league.
    UNIQUE (username, league_id),

    -- Team names are unique within a league.
    UNIQUE (league_id, name)
);

CREATE TABLE team_players (
    team_id   INTEGER NOT NULL,
    league_id INTEGER NOT NULL,
    season    INTEGER NOT NULL,
    round     INTEGER NOT NULL,
    slot      INTEGER NOT NULL,
    player_id TEXT NOT NULL,

    -- A team has exactly one player per occupied slot/round.
    PRIMARY KEY (team_id, round, slot),

    -- Also guarantees that league_id matches the team's league.
    FOREIGN KEY (team_id, league_id)
        REFERENCES teams(id, league_id)
        ON DELETE CASCADE,

    FOREIGN KEY (player_id, season, round)
        REFERENCES players(id, season, round),

    -- A player can only belong to one team in a league/round.
    UNIQUE (league_id, round, player_id)
);
