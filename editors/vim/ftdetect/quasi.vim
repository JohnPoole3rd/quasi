"! ftdetect/quasi.vim — attach the quasi filetype to *.quasi files
" (both source modules and package manifests). Install by copying or
" symlinking this directory into ~/.vim (or your plugin manager's
" runtimepath). See editors/README.md.

au BufRead,BufNewFile *.quasi setfiletype quasi
