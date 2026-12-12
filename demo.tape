# Drives the release binary; CI builds it first (see .github/workflows/record.yml).
Output assets/demo.gif

Set Shell bash
Set FontSize 18
Set Width 1000
Set Height 600
Set Padding 16
Set Framerate 24
Set Theme "Builtin Dark"

Hide
Type "clear && ./target/release/itlogsandwich"
Enter
Show

Sleep 4.5s
Type "2"
Sleep 3s
Type "3"
Sleep 3s
Type "1"
Sleep 3s
Type "q"
Sleep 500ms
