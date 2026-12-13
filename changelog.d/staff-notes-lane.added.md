- A lane of notes can be drawn on a staff (**Drawn as** **Staff** in its settings, or
  `--lane-instrument A:staff`): its notes move right to left past a play line, each on the staff
  by its pitch with a tail as long as it lasts, at the speed notes fall on the other lanes. The
  clef and key signature stay at the left; accidentals are written against the file's key, a key
  change marked by a double bar; bar lines cross the staff. A song that writes no key gets one
  estimated from the lane's notes, so it is not all accidentals in C.
- A staff lane's **Clef** can be **Auto**, **Treble**, **Bass** or **Grand** (`--lane-clef
  A:grand`), the grand staff split at middle C; Auto picks one for the whole song from its notes.
- **Staff play line** in the View panel (`--staff-line 25|33|50`) stands a staff lane's play line
  a quarter, a third or half of the way across it.
