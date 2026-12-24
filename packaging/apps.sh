# Per app: cargo dir, upstream, binary, display name, desktop details. Sourced by build-deb.sh.
app_up()   { case "$1" in word) echo wordcraft;; powerpoint) echo deckcraft;; excel) echo gridcraft;; esac; }
app_name() { case "$1" in word) echo "Reefora Writer";; powerpoint) echo "Reefora Slides";; excel) echo "Reefora Sheets";; esac; }
# The name before Reefora. Windows install folders and file type ids keep it, so an update replaces the old version.
app_old_name() { case "$1" in word) echo Word;; powerpoint) echo PowerPoint;; excel) echo Excel;; esac; }
# Search words for the launcher, with the earlier names.
app_keywords() { case "$1" in
  word) echo "Word;Craft Word;Craft Suite;WordCraft;Document;";;
  powerpoint) echo "PowerPoint;Craft PowerPoint;Craft Suite;DeckCraft;Presentation;";;
  excel) echo "Excel;Craft Excel;Craft Suite;GridCraft;Spreadsheet;";;
  esac; }
app_icon() { case "$1" in word) echo word;; powerpoint) echo slide;; excel) echo sheet;; esac; }
app_generic() { case "$1" in word) echo "Word Processor";; powerpoint) echo "Presentation";; excel) echo "Spreadsheet";; esac; }
app_cats() { case "$1" in word) echo "Office;WordProcessor;";; powerpoint) echo "Office;Presentation;";; excel) echo "Office;Spreadsheet;";; esac; }
app_mime() { case "$1" in
  word) echo "application/vnd.openxmlformats-officedocument.wordprocessingml.document;application/vnd.ms-word.document.macroEnabled.12;application/vnd.openxmlformats-officedocument.wordprocessingml.template;application/vnd.ms-word.template.macroEnabled.12;application/msword;application/msword-template;application/vnd.oasis.opendocument.text;application/rtf;text/rtf;text/markdown;text/x-markdown;";;
  powerpoint) echo "application/x-deckcraft;application/vnd.openxmlformats-officedocument.presentationml.presentation;application/vnd.openxmlformats-officedocument.presentationml.template;application/vnd.openxmlformats-officedocument.presentationml.slideshow;";;
  excel) echo "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet;application/vnd.ms-excel.sheet.macroEnabled.12;application/vnd.ms-excel.sheet.binary.macroEnabled.12;application/vnd.oasis.opendocument.spreadsheet;text/csv;text/tab-separated-values;";;
  esac; }
app_desc() { case "$1" in
  word) echo "Word processor: .docx, .odt, .rtf, .md";;
  powerpoint) echo "Presentations: .pptx";;
  excel) echo "Spreadsheets: .xlsx, .ods, .csv";;
  esac; }
