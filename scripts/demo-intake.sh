#!/bin/sh
# Shows the AI call intake to a client, and what happens when it breaks (README §Demo the AI call
# intake). Runs CRMS on this machine with its own database, crms_demo; only `call <n> <url>` ever
# reaches another server.
set -eu
cd "$(dirname "$0")/.."

URL=http://127.0.0.1:3000
PORT_PG=${PGPORT:-5432}
DB=crms_demo
EMAIL=ana@demo.test
PASSWORD='correct horse demo' # only for crms_demo, on this machine
DIR=target/demo

die() { echo "demo-intake: $*" >&2; exit 1; }
sql() { psql -h localhost -p "$PORT_PG" -d "$DB" -v ON_ERROR_STOP=1 -qAt -c "$1"; }
running() { [ -f $DIR/pid ] && [ "$(ps -p "$(cat $DIR/pid)" -o comm= 2>/dev/null | xargs basename 2>/dev/null)" = crms ]; }
need_app() { running || die "the demo isn't running; run: $0 start"; }

stop_app() {
  if running; then
    kill "$(cat $DIR/pid)"
    while running; do sleep 0.2; done
  fi
  rm -f $DIR/pid
}

# Starts the app in the background with the LLM key given, and intake on once Ana has signed up.
run_app() {
  stop_app
  curl -s -o /dev/null "$URL/healthz" && die "port 3000 is in use; stop what runs there first"
  workspace=$(sql "select m.workspace_id from memberships m join users u on u.id = m.user_id where u.email = '$EMAIL'" 2>/dev/null || true)
  # No email leaves the demo. Links in chat posts open this app.
  env -u RESEND_API_KEY -u CLIENT_IP_HEADER HOST=127.0.0.1 PORT=3000 PUBLIC_URL=$URL \
    DATABASE_URL="postgres://localhost:$PORT_PG/$DB" INTAKE_SECRET=demo CRON_SECRET=demo \
    INTAKE_WORKSPACE_ID="$workspace" LLM_API_KEY="$1" target/release/crms >$DIR/log 2>&1 &
  echo $! >$DIR/pid
  tries=0
  until curl -sf -o /dev/null "$URL/healthz"; do
    tries=$((tries + 1))
    { [ $tries -lt 100 ] && running; } || die "the app didn't start; see $DIR/log"
    sleep 0.2
  done
}

# The real LLM settings, from the shell or .env.
load_env() {
  # shellcheck disable=SC1091
  if [ -z "${LLM_API_KEY:-}" ] && [ -f .env ]; then set -a; . ./.env; set +a; fi
  [ -n "${LLM_API_KEY:-}" ] || die "set LLM_API_KEY in your shell or in .env first"
}

transcript() {
  case $1 in
    1) echo "Agent: Thanks for calling, how can I help? Caller: Hi, this is Mia Santos, Head of Operations at Acme Rockets. We have 40 sales reps and want pricing for the Enterprise plan. Agent: Of course. What is your email? Caller: mia@acmerockets.test. Agent: We will send you a quote by Friday. Caller: Perfect, thank you." ;;
    2) echo "Agent: Hello, how can I help? Caller: It is Daniel Cruz, IT manager at Harbor Logistics. Our contract ends next month and we want to renew, but we need ten more seats. Agent: I will ask your account executive to call you tomorrow at 10. Caller: Great, talk then." ;;
    3) echo "Agent: Hello, how can I help? Caller: Hi, this is Leo from Nowhere Bakery. Do you sell flour? Agent: Sorry, we do not. Caller: Okay, bye." ;;
    *) die "there are sample Calls 1, 2 and 3" ;;
  esac
}

case ${1:-} in
start)
  load_env
  command -v psql >/dev/null || die "psql isn't installed"
  pg_isready -q -h localhost -p "$PORT_PG" || die "Postgres isn't running (Homebrew: brew services start postgresql@17)"
  cargo build --release
  topcoat asset bundle --release
  mkdir -p $DIR
  sql "select 1" >/dev/null 2>&1 || createdb -h localhost -p "$PORT_PG" $DB
  run_app "$LLM_API_KEY"
  if [ -z "$workspace" ]; then
    curl -sf -o /dev/null "$URL/sign-up" -H "Origin: $URL" --data-urlencode name=Ana \
      --data-urlencode "email=$EMAIL" --data-urlencode "password=$PASSWORD"
    sql "update users set email_verified_at = now() where email = '$EMAIL';
      insert into companies (workspace_id, id, name, owner, win_probability, interaction_date, interaction_type, tags)
      select m.workspace_id, c.id, c.name, u.name, c.win, current_date, 'Discovery', c.tags
      from users u join memberships m on m.user_id = u.id,
        (values ('acme-rockets', 'Acme Rockets', 40, '{Enterprise}'::text[]),
                ('harbor-logistics', 'Harbor Logistics', 70, '{Enterprise}')) as c(id, name, win, tags)
      where u.email = '$EMAIL'"
    run_app "$LLM_API_KEY" # again, now that there is a Workspace for its Calls
  fi
  echo "Ready: $URL/sign-in  email: $EMAIL  password: $PASSWORD"
  ;;
call)
  n=${2:-1}
  target=${3:-$URL}
  if [ "$target" = "$URL" ]; then
    need_app
    secret=demo
  else
    secret=${INTAKE_SECRET:-}
    [ -n "$secret" ] || die "set INTAKE_SECRET to that server's secret first"
  fi
  text=$(transcript "$n")
  body="{\"caller\":\"+63 917 555 010$n\",\"transcript\":\"$text\"}"
  signature=$(printf %s "$body" | openssl dgst -sha256 -hmac "$secret" | awk '{print $NF}')
  curl -sSf -o /dev/null "$target/api/v1/intake/calls" -H 'Content-Type: application/json' \
    -H "X-Signature-256: sha256=$signature" -d "$body"
  if [ "$target" != "$URL" ]; then
    echo "Sent Call $n; see $target/intake"
    exit
  fi
  echo "Sent Call $n; the LLM is reading it..."
  id=$(sql "select max(id) from inbound_calls")
  tries=0
  while [ "$(sql "select status from inbound_calls where id = $id")" = received ] && [ $tries -lt 35 ]; do
    tries=$((tries + 1))
    sleep 1
  done
  sql "select status || ': ' || coalesce(error, summary, 'still waiting') from inbound_calls where id = $id"
  ;;
break)
  need_app
  # shellcheck disable=SC1091
  if [ -f .env ]; then set -a; . ./.env; set +a; fi
  run_app revoked
  echo "The LLM key is now a revoked one. Send a Call: it is saved, but fails."
  ;;
alert)
  need_app
  # Instead of waiting: everything so far happened 3 hours earlier. Then the scheduled job runs.
  sql "update inbound_calls set received_at = received_at - interval '3 hours', processed_at = processed_at - interval '3 hours'"
  curl -sSf -o /dev/null "$URL/api/v1/intake/retry" -H 'Authorization: Bearer demo'
  if [ "$(sql "select count(*) from notifications where intake_stalled")" = 1 ]; then
    echo "3 hours later: the alert is in the bell. Reload the page."
  else
    echo "3 hours later: no alert, as no Call is waiting since the last processed one."
  fi
  ;;
fix)
  need_app
  load_env
  run_app "$LLM_API_KEY"
  echo "The LLM key works again. Click Replay on $URL/intake."
  ;;
stop)
  stop_app
  echo "Stopped. The demo's data is kept; \"$0 reset\" deletes it."
  ;;
reset)
  stop_app
  dropdb --if-exists -h localhost -p "$PORT_PG" $DB
  echo "Deleted the $DB database."
  ;;
*)
  cat <<EOF
Usage: $0 <step>
  start           build and run CRMS with its own demo database (needs LLM_API_KEY)
  call <n> [url]  send sample Call 1 (pricing), 2 (renewal) or 3 (no known Company);
                  with a url, to that server, signed with INTAKE_SECRET
  break           swap the LLM key for a revoked one
  alert           move the Calls 3 hours back and run the scheduled check
  fix             put the working LLM key back
  stop            stop the app
  reset           stop it and delete the demo database
EOF
  exit 1
  ;;
esac
