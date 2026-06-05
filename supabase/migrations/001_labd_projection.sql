create table if not exists evidence_records (
  id bigserial primary key,
  kind text not null,
  payload_json jsonb not null,
  inserted_at timestamptz not null default now()
);

create table if not exists lab_receipts (
  content_hash text primary key,
  tuple_hash text not null,
  envelope_hash text not null,
  who text not null,
  did text not null,
  status text not null,
  receipt jsonb not null,
  inserted_at timestamptz not null default now()
);

create or replace view register_admission_context as
select
  coalesce(jsonb_agg(payload_json) filter (where kind = 'register.passport'), '[]'::jsonb) as passports,
  coalesce(jsonb_agg(payload_json) filter (where kind = 'register.visa'), '[]'::jsonb) as visas,
  coalesce(jsonb_agg(payload_json) filter (where kind = 'register.gate'), '[]'::jsonb) as gates
from evidence_records;
