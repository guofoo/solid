# Read the numbers and their checking state from the same accessibility snapshot.
measure() {
    rc ui find role=static_text | awk -F'"' '
        /checking exact geometry/ { pending=1 }
        $2 ~ / mm3$/ && $2 ~ / x / { reading=$2 }
        END { if (!pending && reading!="") print reading }'
}

measure_size() { measure | sed 's/,.*//'; }
