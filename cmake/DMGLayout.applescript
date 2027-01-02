on run arguments
    set volumeName to item 1 of arguments

    tell application "/System/Library/CoreServices/Finder.app"
        -- CPack has mounted the image, but Finder may still be discovering it.
        repeat with attempt from 1 to 10
            try
                open (disk volumeName)
                exit repeat
            on error messageText number errorNumber
                if attempt = 10 then error messageText number errorNumber
                delay 1
            end try
        end repeat

        tell disk volumeName
            set installerWindow to container window
            set current view of installerWindow to icon view
            set toolbar visible of installerWindow to false
            set statusbar visible of installerWindow to false
            set sidebar width of installerWindow to 0
            -- The artwork is 660 × 420 points, plus room for the title bar.
            set bounds of installerWindow to {160, 160, 820, 608}

            set viewOptions to icon view options of installerWindow
            set arrangement of viewOptions to not arranged
            set icon size of viewOptions to 76
            set text size of viewOptions to 12
            set label position of viewOptions to bottom
            set shows item info of viewOptions to false
            set background picture of viewOptions to file ".background:background.png"

            -- Finder draws these icons over the two wells in the artwork.
            set position of item "Inkwell.app" to {421, 232}
            set position of item "Applications" to {577, 232}
            close installerWindow
        end tell
    end tell
end run
