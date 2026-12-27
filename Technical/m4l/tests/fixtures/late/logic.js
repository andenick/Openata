function run(notes, ctx, P) { for (var i = 0; i < notes.length; i++) notes[i].velocity *= P.amount / 100; return notes; }
