-- Shows the User Library that was found and lets the person choose another. Answers with a folder,
-- or with nothing if the devices should not be copied.
on run argv
	set found to item 1 of argv
	activate
	if found is "" then
		set answer to button returned of (display dialog "No Ableton User Library was found, so there is no place yet for the Max for Live devices." & return & return & "If you use Live, its Settings > Library shows the folder." buttons {"Do not copy them", "Choose folder…"} default button "Choose folder…" with title "Common Tone")
	else
		set answer to button returned of (display dialog "The Max for Live devices will be copied into your Ableton User Library:" & return & return & found & return & return & "Live's Settings > Library shows which folder it uses." buttons {"Do not copy them", "Other folder…", "Copy"} default button "Copy" with title "Common Tone")
	end if
	if answer is "Copy" then return found
	if answer is "Do not copy them" then return ""
	return POSIX path of (choose folder with prompt "Choose your Ableton User Library")
end run
