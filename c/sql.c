#include "sqlite3.h"
#include <stdint.h>
#include <string.h>

#define DB ((sqlite3 *)(uintptr_t)db)
#define ASKED ((sqlite3_stmt *)(uintptr_t)asked)

static uint64_t copy(const void *text, size_t len, uint8_t *out, size_t room) {
    if (text && len <= room) memcpy(out, text, len);
    return text ? len : 0;
}

static uint64_t open_db(const uint8_t *path, size_t len, int how) {
    sqlite3 *db = 0;
    char name[4096];
    if (len >= sizeof name) return 0;
    memcpy(name, path, len);
    name[len] = 0;
    if (sqlite3_open_v2(name, &db, how, 0) == SQLITE_OK && how != SQLITE_OPEN_READONLY) sqlite3_busy_timeout(db, 5000);
    return (uintptr_t)db;
}

uint64_t skep_sql_open(const uint8_t *path, size_t len) {
    return open_db(path, len, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE);
}

uint64_t skep_sql_readonly(const uint8_t *path, size_t len) {
    return open_db(path, len, SQLITE_OPEN_READONLY);
}

int32_t skep_sql_close(uint64_t db) { return sqlite3_close(DB); }

int32_t skep_sql_code(uint64_t db) { return sqlite3_errcode(DB); }

uint64_t skep_sql_why(uint64_t db, uint8_t *out, size_t room) {
    const char *why = sqlite3_errmsg(DB);
    return copy(why, strlen(why), out, room);
}

/* Runs every statement of the text, without its rows. */
int32_t skep_sql_run(uint64_t db, const uint8_t *text, size_t len) {
    const char *at = (const char *)text, *end = at + len;
    while (at < end) {
        sqlite3_stmt *asked = 0;
        int code = sqlite3_prepare_v2(DB, at, (int)(end - at), &asked, &at);
        while (code == SQLITE_OK && asked && sqlite3_step(asked) == SQLITE_ROW) {}
        if (code == SQLITE_OK) code = sqlite3_finalize(asked);
        if (code != SQLITE_OK) return code;
    }
    return SQLITE_OK;
}

uint64_t skep_sql_prepare(uint64_t db, const uint8_t *text, size_t len) {
    sqlite3_stmt *asked = 0;
    sqlite3_prepare_v2(DB, (const char *)text, (int)len, &asked, 0);
    return (uintptr_t)asked;
}

int32_t skep_sql_give_text(uint64_t asked, int32_t at, const uint8_t *text, size_t len) {
    return sqlite3_bind_text64(ASKED, at, len ? (const char *)text : "", len, SQLITE_TRANSIENT, SQLITE_UTF8);
}

int32_t skep_sql_give_number(uint64_t asked, int32_t at, int64_t value) { return sqlite3_bind_int64(ASKED, at, value); }

int32_t skep_sql_give_nothing(uint64_t asked, int32_t at) { return sqlite3_bind_null(ASKED, at); }

int32_t skep_sql_step(uint64_t asked) { return sqlite3_step(ASKED); }

int32_t skep_sql_columns(uint64_t asked) { return sqlite3_column_count(ASKED); }

int32_t skep_sql_kind(uint64_t asked, int32_t column) { return sqlite3_column_type(ASKED, column); }

int64_t skep_sql_number(uint64_t asked, int32_t column) { return sqlite3_column_int64(ASKED, column); }

uint64_t skep_sql_text(uint64_t asked, int32_t column, uint8_t *out, size_t room) {
    const void *text = sqlite3_column_text(ASKED, column);
    return copy(text, (size_t)sqlite3_column_bytes(ASKED, column), out, room);
}

int32_t skep_sql_reset(uint64_t asked) { return sqlite3_reset(ASKED); }

int32_t skep_sql_drop(uint64_t asked) { return sqlite3_finalize(ASKED); }

int64_t skep_sql_last(uint64_t db) { return sqlite3_last_insert_rowid(DB); }
