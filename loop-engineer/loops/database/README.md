---
kind: domain
domain: database
status: active
goal: Monitor query performance, index needs, migration status, backup health
cadence: 12h
tags: [database, infra, performance]
---

# Database — Performance & Health Loop

This domain monitors PostgreSQL performance and maintenance needs. The
production database is Neon PostgreSQL 17 (see `README.md` and `SYSTEM.md`);
Redis is Upstash, not a host service.

## Outputs
- Slow query signals → `loop-engineer/artifacts/signals` (type: slow-query)
- Index/migration tasks → `loop-engineer/artifacts/tasks` (type: db-optimization)
- Backup/health tickets → `loop-engineer/artifacts/tickets` (type: db-health)
- Run history → this file's `## Timeline`

**Artifacts are public:** never write connection strings, credentials or raw
hostnames into them.

## Trigger
Runs every 12 hours at 04:00 and 16:00 UTC (`0 4,16 * * *`, timezone UTC).

**Prompt:**
> Connect to the production Neon PostgreSQL database. Run pg_stat_statements for top 20 slow queries. Check index usage (idx_scan = 0). Check largest tables. Verify backup/PITR status. Create signals for queries > 100ms avg. Create tasks for unused indexes / missing indexes.

## Workflow
1. Connect with the read-only database connection string from the deployment environment (the variable name is not documented in this repository's environment table — confirm it before enabling): `psql "$DATABASE_URL" -c "SELECT query, mean_exec_time, calls FROM pg_stat_statements ORDER BY mean_exec_time DESC LIMIT 20;"`
2. Check unused indexes with size: `SELECT relname AS table, indexrelname AS index, idx_scan, pg_size_pretty(pg_relation_size(indexrelid)) AS size FROM pg_stat_user_indexes WHERE idx_scan = 0 AND schemaname = 'public' ORDER BY pg_relation_size(indexrelid) DESC;`
3. Check largest tables (size only — `pg_total_relation_size` is not a bloat measure; use `pgstattuple` if available for dead-tuple ratio): `SELECT schemaname, tablename, pg_size_pretty(pg_total_relation_size(schemaname||'.'||tablename)) AS size FROM pg_tables WHERE schemaname='public' ORDER BY pg_total_relation_size(schemaname||'.'||tablename) DESC LIMIT 10;`
4. Verify backup/PITR status through the Neon console/API — no PostgreSQL backup path is documented in this repository; confirm the check before enabling
5. For queries > 100ms avg: create slow-query signal with query, avg_time, calls
6. For unused indexes > 100MB: create db-optimization task (DROP INDEX)
7. For missing indexes (seq_scan > 1000 on large table): create db-optimization task (CREATE INDEX)
8. Add timeline entry

## Pequi Critical Queries to Watch
- Property search (text search across 5 columns)
- User session lookup by token
- Contract queries by user + status
- AI chat message history

(Query names/columns come from the application schema, which is not in this
repository; verify them against the production schema before enabling.)

## Verify before enabling
- Neon access and the connection-string environment variable name are not documented in this repository; confirm both.
- `pg_stat_statements` must be enabled on the target database (Neon supports the extension; confirm it is installed with `CREATE EXTENSION IF NOT EXISTS pg_stat_statements` or the Neon console).
- Backup/PITR inspection requires Neon console/API access; there is no local backup directory to check.
- The `postgres-analysis` skill is not stored in this repository; confirm it is installed in the target Hermes profile.

## Timeline
- 2026-06-20: Loop contract created. Ready for first run.
- 2026-12-15: Contract audited: replaced stale droplet/SSH/PostgreSQL-service and local-backup assumptions with Neon/psql workflow, fixed index-size query, marked model/env assumptions unverified.
