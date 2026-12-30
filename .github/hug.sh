#!/bin/bash
# Hugs every program under $WHERE, for action.yml. A mistake or a test that fails
# ends in an error on its line. A program without tests gets a notice and no error,
# because it may be a part of another one.
set -uo pipefail

here=${WHERE:-.}
summary=${GITHUB_STEP_SUMMARY:-/dev/null}
word=stop-$RANDOM$RANDOM$RANDOM
hugged=0 bad=0 none=0 rows=

# what a program prints is only text, also when it looks like a command to GitHub
show() {
    echo "::stop-commands::$word"
    printf '%s\n' "$1"
    echo "::$word::"
}

if [ ! -e "$here" ]; then
    echo "::error::There is no $here in this repository"
    exit 1
fi

while IFS= read -r -d '' f; do
    f=${f#./}
    if ! said=$("$BEARHUG" check "$f" --json 2>&1); then
        bad=$((bad + 1))
        rows+="| $f | doesn't build |"$'\n'
        # a new line inside a message would end it
        printf '%s\n' "$said" | jq -rR 'def esc: tostring | gsub("%"; "%25") | gsub("\r"; "%0D") | gsub("\n"; "%0A");
            def part: esc | gsub(":"; "%3A") | gsub(","; "%2C");
            (fromjson? // {message: .}) as $m
            | "::error file=\($m.file // "" | gsub("\\\\"; "/") | part),line=\($m.line // 1),col=\($m.col // 1),title=\($m.code // "bearhug" | part)::"
              + ($m.message | esc) + (if $m.fix then "%0Afix: " + ($m.fix | esc) else "" end)'
        continue
    fi
    said=$("$BEARHUG" hug "$f" 2>&1)
    if [ $? -eq 0 ]; then
        hugged=$((hugged + 1))
        rows+="| $f | hugged |"$'\n'
        echo "::group::$f"
        show "$said"
        echo "::endgroup::"
    elif [[ $said == *"It has no tests"* ]]; then
        none=$((none + 1))
        rows+="| $f | no tests |"$'\n'
        echo "::notice file=$f::This program has no tests, so nobody knows what it does"
    else
        bad=$((bad + 1))
        rows+="| $f | a test failed |"$'\n'
        show "$said"
        echo "::error file=$f::A test failed. The log says which one"
    fi
done < <(find "$here" -name '*.bear' -not -path '*/.*/*' -type f -print0 | sort -z)

all=$((hugged + bad + none))
if [ $all -eq 0 ]; then
    echo "::error::There is no .bear file in $here"
    exit 1
fi
{
    echo "### Hugged $hugged of $all"
    echo
    echo "| program | |"
    echo "| --- | --- |"
    printf '%s' "$rows"
} >> "$summary"
echo "Hugged $hugged of $all. $bad to fix, $none without tests."
[ $bad -eq 0 ]
