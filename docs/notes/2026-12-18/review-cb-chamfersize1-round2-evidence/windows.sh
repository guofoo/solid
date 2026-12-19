set -e
command python3 -u "$P/win.py" main loft save
command python3 -u "$P/win.py" head loft save "$P/main-loft-save/loft.solid"
/usr/bin/cmp "$P/main-loft-save/loft.solid" "$P/head-loft-save/loft.solid" || echo "Save changed bytes"
command python3 -u "$P/win.py" main loft reopen "$P/head-loft-save/loft.solid"
command python3 -u "$P/win.py" main prism read
command python3 -u "$P/win.py" main cyl10 read "$P/cyl10.solid"
command python3 -u "$P/win.py" main high0.01 read "$P/high0.01.solid"
