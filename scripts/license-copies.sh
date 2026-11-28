#!/bin/sh
# The native build ships only src/, assets/ and data/. So the license and the notice are also in assets/curios/,
# and they must be the same as the files at the top. Run by `make check`.
for f in LICENSE:assets/curios/license.txt NOTICE.md:assets/curios/notice.md; do
    if ! cmp -s "${f%%:*}" "${f#*:}"; then
        echo "license-copies: ${f#*:} differs from ${f%%:*}; copy it again: cp ${f%%:*} ${f#*:}" >&2
        exit 1
    fi
done
