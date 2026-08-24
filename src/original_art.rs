// WeatherSpect artwork ported from Kirk Baucom's WeatherSpect 1.11.
// Original project: https://robobunny.com/projects/weatherspect/html/

#[rustfmt::skip]
#[derive(Clone, Copy)]
pub struct OriginalArt { pub key: &'static str, pub frames: &'static [&'static [&'static str]] }

#[rustfmt::skip]
pub const ORIGINAL_ART: &[OriginalArt] = &[
    OriginalArt { key: "add_environment.sign", frames: &[
        &[" ____________________________", "|                            |\\", "|                            ||", "|                            ||", "|                            ||", "|____________________________||", "`------------.  ,-------------'", "             |  |", "             |  |"],
    ] },
    OriginalArt { key: "add_environment.sun", frames: &[
        &["  \\??|??/", "   .---.", "-?|     |?-", "   '---'", "  /??|??\\"],
    ] },
    OriginalArt { key: "add_environment.moon", frames: &[
        &["  .---.", " /  O  \\", "| o     |", " \\  o O/", "  '---'"],
        &["  .-.", " /  O\\", "| o   )", " \\  o/", "  '-'"],
        &["  .-.", " / /", "|  |", " \\ \\", "  '-`"],
        &["", "", "", "", ""],
        &["    .-.", "     \\ \\", "     |  |", "     / /", "    '-'"],
        &["    .-.", "   /O  \\", "  (     |", "   \\o O/", "    '-'"],
    ] },
    OriginalArt { key: "add_tree.tree", frames: &[
        &["", "", "", "", "", "", "", "", "", "", "      ,", "     lr"],
        &["", "", "", "", "", "", "", "", "", "", "", "    .-'-."],
        &["", "", "", "", "", "", "", "", "     <|", "      |>", "      |", "   .-' '-."],
        &["", "", "", "", "", "    , ,-", "     \\  } ,", "    {    /", "     \\  .-", "      ||", "      ||", "   .-'  '-."],
        &["", "", "       -", "    ,-' }", "   {     -,", "  {        }", "   -,       }", "    {\\   ,-'", "      | /", "      ||", "      ||", "   .-'  '-."],
        &["     ,-", "    (  }", "  ,^    '),", " (         }", "{           )", " '-.       /,", "  {         }", "   -.    ,-'", "     |  }", "     | |", "     | |", "  .-'   '-."],
        &["     ,-", "    (  }", "  ,^    '),", " ( lr      }", "{      lr   )", " '-.       /,", "  {     lr  }", "   -.    ,-'", "     |  }", "     | |", "     | |", "  .-'   '-."],
        &["     ,-", "    (  }", "  ,^    '),", " (         }", "{           )", " '-.       /,", "  {         }", "   -.    ,-'", "     |  }", "     | |", "     | |", "  .-'   '-."],
        &["", "", "", "     ^   /", "   < ,-'> /", " ^  \\\\\\  ^  ^", "  -,   / /-,", "    \\\\\\  //", "     | |/", "     | |", "     | |", "  .-'   '-."],
        &["", "", "", "", "", "", "", "", "", "      _", "     | |", "  .-'   '-."],
    ] },
    OriginalArt { key: "add_tree.tree_mask", frames: &[
        &["", "", "", "", "", "", "", "", "", "", "      G", "     ff"],
        &["", "", "", "", "", "", "", "", "", "", "", "    KKGKK"],
        &["", "", "", "", "", "", "", "", "     GK", "      KG", "      K", "   KKK KKK"],
        &["", "", "", "", "", "    G GG", "     g  G G", "    G    g", "     g  gG", "      KK", "      KK", "   KKK  KKK"],
        &["", "", "       G", "    GGG G", "   G     GG", "  G        G", "   GG       G", "    GG   GGG", "      K G", "      KK", "      KK", "   KKK  KKK"],
        &["     GG", "    G  G", "  GG    GGG", " G         G", "G           G", " GGG       GG", "  G         G", "   GG    GGG", "     K  G", "     K K", "     K K", "  KKK   KKK"],
        &["     GG", "    G  G", "  GG    GGG", " G ff      G", "G      ff   G", " GGG       GG", "  G     ff  G", "   GG    GGG", "     K  G", "     K K", "     K K", "  KKK   KKK"],
        &["     GG", "    G  G", "  GG    GGG", " G         G", "G           G", " GGG       GG", "  G         G", "   GG    GGG", "     K  G", "     K K", "     K K", "  KKK   KKK"],
        &["", "", "", "     y   y", "   y yyyK K", " y  KK  y  y", "  yy   K Kyy", "    KK  KK", "     K KK", "     K K", "     K K", "  KKK   KKK"],
        &["", "", "", "", "", "", "", "", "", "      K", "     K K", "  KKK   KKK"],
    ] },
    OriginalArt { key: "update_precip.precip_cloud", frames: &[
        &["    .-.", " .-(   ).", "(        )", "(__(__.___)"],
    ] },
    OriginalArt { key: "update_precip.precip", frames: &[
        &[" |      |", "  |  |    |", "|  |    |", "      |", " |", "    |    |", "  |   |"],
    ] },
    OriginalArt { key: "update_precip.lightning", frames: &[
        &["    \\/      ", "     \\      ", "     /\\     ", "    /\\ |    ", "   |   \\    ", "  /    /\\   ", "  \\   /  \\  "],
    ] },
    OriginalArt { key: "update_precip.rows", frames: &[
        &["", ""],
    ] },
    OriginalArt { key: "add_cloud.cloud_shapes", frames: &[
        &["   .--.", " .(    )", "(_   )__)", "  '-'"],
        &["   .-.", " .(  _).", "(_. (___)"],
        &["    .-.", " .-(   ).", "(        )", "(_(__.___)"],
    ] },
    OriginalArt { key: "add_pumpkin.image", frames: &[
        &["       ___ [] ___", "     _/   \\)(/   \\_", "    /   /      \\   \\", "  ,'   :   |        `,", "  :             :    :", "  :    :   |         ;", "  \\_            :   _/", "    \\_  \\  |   /  _/", "      \\__________/"],
        &["", "", "", "       ___ [] ___", "     _/   \\)(/   \\_", "    /   /      \\   \\", "  ,'   :   | \\      `,", " /_  \\        |   /  _\\", "/____    \\  _   _______\\"],
    ] },
    OriginalArt { key: "add_pumpkin.color", frames: &[
        &["           GG", "           GG"],
        &["", "", "", "           GG", "           GG"],
    ] },
    OriginalArt { key: "add_turkey.image", frames: &[
        &["                 .--.", " {\\?????????????/ q {\\", " { `\\???????????\\ (-(~`", "{ '.{`\\??????????\\ \\ )", "{'-{ ' \\??.-\"\"'-.?\\ \\", "{._{'.' \\/       '.) \\", "{_.{.   {`            |", "{._{ ' {   ;'-=-.     |", " {-.{.' {  ';-=-.`    /", "  {._.{.;    '-=-   .'", "   {_.-'?`'.__ __,-'", "            ||| ", "           .===,"],
        &["                 .--.", " {\\?????????????/ q {\\", " { `\\???????????\\ (-(~`", "{ '.{`\\??????????\\ \\ )", "{'-{ ' \\??.-\"\"'-.?\\ \\", "{._{'.' \\/       '.) \\", "{_.{.   {` ;'-=-.     |", "{._{ ' {   ';-=-.`    |", " {-.{.' {    '-=-     /", "  {._.{.;           .'", "   {_.-'?`'.__ __,-'", "            //\\\\\\", "          .==,.==,"],
    ] },
    OriginalArt { key: "add_turkey.color", frames: &[
        &["                 cccc", " wy             c g RY", " wyyy           c RRRYY", "wyyyyyy          K R R", "wyyyyyyy  KKKKKKK K R", "wyyyyyyyyK       KKK K", "wyyyyyyyKK            K", "wyyyyyyK   wwwwww     K", " wyyyyyyK  wwwwwww    K", "  wyyyyyK    wwww   KK", "   wyyyy KKKKKKKKKKK", "            YYYY", "          YYYYYYYY"],
    ] },
    OriginalArt { key: "add_ghost.ghost_right", frames: &[
        &["      .-.", "    _/ ..\\", "   ( \\  o/__", "    \\    \\__)", "    /     \\", " __/       \\", "(_.-.._.-._/"],
        &["      .-.", "     / ..\\_", "   __\\  O/ )", "  (___   \\/", "    /     \\", "  _/       \\", " (_.-._.-._/"],
    ] },
    OriginalArt { key: "add_ghost.ghost_left", frames: &[
        &["    .-.", "   /.. \\_", " __\\o  / )", "(__/    /", "  /     \\", " /       \\__", " \\_.-._..-._)"],
        &["    .-.", "  _/.. \\", " ( \\O  /__", "  \\/   ___)", "  /     \\", " /       \\_", " \\_.-._.-._)"],
    ] },
    OriginalArt { key: "add_ghost.color_right", frames: &[
        &[" ", "       gg ", "        R", "", "", "", ""],
    ] },
    OriginalArt { key: "add_ghost.color_left", frames: &[
        &["", "    gg", "    R", "", "", "", ""],
    ] },
    OriginalArt { key: "add_santa.sleigh_left", frames: &[
        &["                                  ./   /=*", "", "\\/?\\/??\\/??\\/", "  \\/?????\\/", "   \\ ^ ^/", "   (1)(2)--)--------\\.", "   |    |  ||==============((~~~~~~~~~~~~~~~))", "    2__/             ,|??????\\. * * * * * ./", "      ||^||\\.____./||?|????????\\_________/", "      ||?||?????||?||?A??????????||??||", "      <>?<>?????<>?<>????????(___||__||___)"],
    ] },
    OriginalArt { key: "add_santa.sleigh_color_left", frames: &[
        &["                                  RR   RRW", "", "ww ww  ww  ww", "  ww     ww", "   w    w", "   wgwwgw  K          ", "           KKKKKKKKKKKKKKKKrrrrrrrrrrrrrrrrrrr", "    1                        rr 2 3 4 5 6 rr", "                               rrrrrrrrrrr", "                                 KK  KK", "                             KKKKKKKKKKKKKK"],
    ] },
    OriginalArt { key: "add_santa.sleigh_right", frames: &[
        &["    *=\\   \\.", "", "                                 \\/??\\/??\\/?\\/", "                                   \\/?????\\/", "                                     \\^ ^ /", "                        ./--------(--(2)(1)", "((~~~~~~~~~~~~~~~))==============||  |    |", "  \\. * * * * * ./??????|,             \\__2", "    \\_________/????????|?||\\.____./||^||", "       ||??||??????????A?||?||?????||?||", "   (___||__||___)????????<>?<>?????<>?<>", ""],
    ] },
    OriginalArt { key: "add_santa.sleigh_color_right", frames: &[
        &["    WRR   RR", "", "                                 ww  ww  ww ww", "                                   ww     ww", "                                     w    w", "                                  K  wgwwgw", "rrrrrrrrrrrrrrrrrrrKKKKKKKKKKKKKKKK", "  rr 6 5 4 3 2 rr                        1", "    rrrrrrrrrrr", "       KK  KK", "   KKKKKKKKKKKKKK"],
    ] },
    OriginalArt { key: "add_santa.santa_image", frames: &[
        &["     (_____)", "   __((^o^))__", "  /   (   )   \\", " / |   ( )   | \\", "''(~~~~~~~~~~~)''"],
        &["...??(_____)", " \\ \\_((^o^))__", "  \\   (   )   \\", "   |   ( )   | \\", "  (~~~~~~~~~~~)''"],
        &["     (_____)??...", "   __((^o^))_/ /", "  /   (   )   /", " / |   ( )   |", "''(~~~~~~~~~~~)"],
        &["...  (_____)??...", " \\ \\_((^o^))_/ /", "  \\   (   )   /", "   |   ( )   |", "  (~~~~~~~~~~~)"],
    ] },
    OriginalArt { key: "add_santa.santa_colors", frames: &[
        &["     WWWWWWW", "   RRwwbrbwwRR", "  R   w   w   R", " R R   w w   R R", "WWwWWWWWWWWWWWwWW"],
        &["WWW  WWWWWWW", " R RRwwbrbwwRR", "  R   w   w   R", "   R   w w   R R", "  wWWWWWWWWWWWwWW"],
        &["     wWWWWWw  WWW", "   RRwwbrbwwRR R", "  R   w   w   R", " R R   w w   R", "WWwWWWWWWWWWWWw"],
        &["WWW  wWWWWWw  WWW", " R RRwwbrbwwRR R", "  R   w   w   R", "   R   w w   R", "  wWWWWWWWWWWWw"],
    ] },
    OriginalArt { key: "add_snowflake.flakes", frames: &[
        &["      .", "      :", "'.___/*\\___.'", "  \\* \\ / */", "   >--X--<", "  /*_/ \\_*\\", ".'???\\*/???'.", "      :", "      '"],
        &["   ..????..", "   '\\????/'", "     \\\\\\//", "_.__\\\\\\\\\\///__._", " '??///\\\\\\\\\\??'", "     //\\\\\\\\", "   ./????\\.", "   ''????''"],
        &["     .:.", "..???\\o/???..", ":o|???|???|o:", " ~ '. ' .' ~", "     >O<", " _ .' . '. _", ":o|???|???|o:", "''???/o\\???''", "     ':'"],
        &["     o", "o ???:??? o", "  '.\\'/.'", "  :->@<-:", "  .'/.\\'.", "o ???:??? o", "     o"],
        &["   *??.??*", " . _\\/ \\/_ .", "  \\  \\ /  /", "-==>: X :<==-", "  / _/ \\_ \\", " '  /\\ /\\  '", "   *??'??*"],
        &["   ._????_.", "   (_)??(_)", "    .\\::/.", "_.=._\\\\\\//_.=._", " '=' //\\\\\\ '='", "    '/::\\'", "   (_)??(_)", "   '??????'"],
        &["  '.|??|.'", ".?~~\\  /~~?.", "_\\_._\\/_._/_", " / ' /\\ ' \\", "'?__/  \\__?'", "  .'|??|'."],
        &["   .??????.", "   _\\/??\\/_", "    _\\/\\/_", "_\\_\\_\\/\\/_/_/_", " / /_/\\/\\_\\ \\", "    _/\\/\\_", "    /\\??/\\", "   '??????'"],
        &["   <> \\??/ <>", "   \\_\\/??\\/_/", "      \\\\\\//", "_<>_\\_\\<>/_/_<>_", " <> / /<>\\ \\ <>", "    _ //\\\\\\ _", "   / /\\??/\\ \\", "   <> /??\\ <>"],
        &["   _????_", "  /_/??\\_\\ ", "    \\\\\\//", "/\\_\\\\\\><//_/\\", "\\/ //><\\\\\\ \\/", "   _//\\\\\\_", "  \\_\\??/_/"],
        &["      \\o/", "  _o/.:|:.\\o_", "    .\\:|:/.", "-=>>::>o<::<<=-", "  _ '/:|:\\' _", "   o\\':|:'/o ", "      /o\\"],
    ] },
    OriginalArt { key: "add_flames.flames_img", frames: &[
        &["    /\\", " /\\/  \\", "{ \\ ( )\\"],
        &["  /\\", " /  \\/\\", "{ \\ ( )\\"],
    ] },
    OriginalArt { key: "add_snowman.tiny_snowman", frames: &[
        &["  _==_ _", "_,(\",)|_|", " \\/. \\-|", " ( :  )|"],
    ] },
    OriginalArt { key: "add_snowman.tiny_mask", frames: &[
        &["  KKKK y", "BBWcyWyyy", " BWK WBy", " W K  Wy"],
    ] },
    OriginalArt { key: "add_snowman.small_snowman", frames: &[
        &["     _", "   _[_]_", "v???(\")", "`--( : )--<", "  (  :  )", "  `-...-'"],
    ] },
    OriginalArt { key: "add_snowman.small_mask", frames: &[
        &["     K", "   KKKKK", "R   WcW", "RRRW K WRRR", "  W  K  W", "  WWWWWWW"],
    ] },
    OriginalArt { key: "add_snowman.large_snowman", frames: &[
        &["      ___", "    _|___|_", "   '=/a a\\='", "     \\~_ / ", "_\\__/ '-' \\__/_", " /  \\  o  /  \\", "   / '---' \\ ", "  |    o    | ", "   \\   o   /", "    '-----'"],
    ] },
    OriginalArt { key: "add_snowman.large_mask", frames: &[
        &["      YYY", "    YYYYYYY", "   YYWc cWYY", "     Wyy W ", "BBBBW yyy WBBBB", " B  W  K  W  B", "   W WWWWW W ", "  W    K    W ", "   W   K   W", "    WWWWWWW"],
    ] },
    OriginalArt { key: "add_satellite.satellite", frames: &[
        &["    __", "   /__/", "   _/", "o-(_)-o", " _/_", "/__/"],
    ] },
    OriginalArt { key: "add_satellite.mask", frames: &[
        &["    KK", "   KKKK", "   Ww", "RwWWWwG", " KwK", "KKKK"],
        &["    KK", "   KKKK", "   Ww", "GwWWWwR", " KwK", "KKKK"],
    ] },
    OriginalArt { key: "add_plane.plane_right", frames: &[
        &[".-.?_????.-.", "\\  `.'___|__\\______", " >-, o o o o o o o L`.", "'-'`.___.---,_______.'", "       /  .'", "      /_.'"],
    ] },
    OriginalArt { key: "add_plane.mask_right", frames: &[
        &["RRRRR    RWW", "RRRRRRRRRRWWWWWWWWW", " RRR c c c c c c cccWW", "RRRRRRRRRWWWWWWWWWWWWW", "       R  WW", "      RWWW"],
    ] },
    OriginalArt { key: "add_plane.plane_left", frames: &[
        &["          .-.????_?.-.", "   ______/__|___`.'  /", ".'_|o o o o o o o ,-<", "`._______,---.___.'`-`", "          `.  \\", "            `._\\"],
    ] },
    OriginalArt { key: "add_plane.mask_left", frames: &[
        &["          WWR    RRRRR", "   WWWWWWWWWRRRRRRRRRR", "WWccc c c c c c c RRR", "WWWWWWWWWWWWWRRRRRRRRR", "          WW  R", "            WWWR"],
    ] },
    OriginalArt { key: "add_pacman.pacman", frames: &[
        &["  .--.??????????.--.", ".'    '.??????.'   .'", "| (O (O|??????|  <'", "|      |??????'.  ` .", "|/\\/\\/\\|????????'--'"],
        &["  .--.??????????.--.", ".'    '.??????.'    '.", "| (O (O|??????|   ---|", "|      |??????'.    .'", "|/\\/\\/\\|????????'--'"],
        &["  .--.??????????.--.", ".'    '.???????'.   '.", "|O) O) |?????????`>  |", "|      |???????. '  .'", "|/\\/\\/\\|????????'--'"],
        &["  .--.??????????.--.", ".'    '.??????.'    '.", "|O) O) |??????|---   |", "|      |??????'.    .'", "|/\\/\\/\\|??????? '--'"],
    ] },
    OriginalArt { key: "add_pacman.pacman_mask", frames: &[
        &["  RRRR          YYYY", "RR    RR      YY   YY", "R WW WWR      Y  YY", "R      R      YY  Y Y", "RRRRRRRR        YYYY"],
        &["  RRRR          YYYY", "RR    RR      YY    YY", "R WW WWR      Y   YYYY", "R      R      YY    YY", "RRRRRRRR        YYYY"],
        &["  bbbb          YYYY", "bb    bb       YY   YY", "bWW WW b         YY  Y", "b      b       Y Y  YY", "bbbbbbbb        YYYY"],
        &["  cccc          YYYY", "cc    cc      YY    YY", "cWW WW c      YYYY   Y", "c      c      YY    YY", "cccccccc        YYYY"],
    ] },
    OriginalArt { key: "add_chicken.right_chicken", frames: &[
        &["      \\|/_", "  _???/o|>", ",` `-'  |", "-  <   /", " `. ,.'", " ,/?\\,", "  '?'"],
        &["      \\|/_", "  _???/o|>", ",` `-'  |", "- ^    /", " `. ,.'", "   |", "  '?`"],
    ] },
    OriginalArt { key: "add_chicken.left_chicken", frames: &[
        &["_\\|/", "<|o\\???_", " |  `-' ',", "  \\   >  -", "   `., .'", "    ,/?\\,", "     `?`"],
        &["_\\|/", "<|o\\???_", " |  `-' ',", "  \\    ^ -", "   `., .'", "      |", "     '?`"],
    ] },
    OriginalArt { key: "add_chicken.right_mask", frames: &[
        &["      RRRR", "       B Y", "  ", "", "", " YY YY", "  Y Y"],
        &["      RRRR", "       B Y", "", "", "", "   Y", "  Y Y"],
    ] },
    OriginalArt { key: "add_chicken.left_mask", frames: &[
        &["RRRR", "Y b", "", "", "", "    YY YY", "     Y Y"],
        &["RRRR", "Y b", "", "", "", "      Y", "     Y Y"],
    ] },
    OriginalArt { key: "add_dog.dog_left", frames: &[
        &["   __", "o-''|\\_____/)", " \\_/|_)     )", "    \\  __  /", "    (_/??(_|"],
        &["   __", "o-''|\\_____/)", " \\_/|_)     )", "    \\  __  /", "    (_/??(_\\"],
        &["   __", "o-''|\\_____/)", " \\_/|_)     )", "    \\  __  /", "    (_|??(_|"],
        &["   __", "o-''|\\_____/)", " \\_/|_)     )", "    \\  __  /", "    (_\\?(_/"],
    ] },
    OriginalArt { key: "add_dog.dog_right", frames: &[
        &["        __", "(\\_____/|''-o", "(     (_|\\_/", " \\  __  /", " |_)??\\_)"],
        &["        __", "(\\_____/|''-o", "(     (_|\\_/", " \\  __  /", " /_)??\\_)"],
        &["        __", "(\\_____/|''-o", "(     (_|\\_/", " \\  __  /", " |_)??|_)"],
        &["        __", "(\\_____/|''-o", "(     (_|\\_/", " \\  __  /", "  \\_)?/_)"],
    ] },
    OriginalArt { key: "add_dog.right_mask", frames: &[
        &["        ", "         CC R", "", "", ""],
    ] },
    OriginalArt { key: "add_dog.left_mask", frames: &[
        &["", "R CC", "", "", ""],
    ] },
    OriginalArt { key: "add_mario.mario_image", frames: &[
        &["     ___", "    /___\\__", "    xCx o--,", "   Xx   Mmm", "     ----", "    / /H_|", "    | |o  \\", "    |\\_P   ,", "    |__^__.", "    |__D|__D"],
        &["", "     ___", "    /___\\__", "    xCx o--,", "   Xx   Mmm", "     ----", "  J//\\___9D", "F| `     |", "LJ--^ __/", "     |__D"],
        &["     ___", "    /___\\__", "    xCx o--,", "   Xx   Mmm", "   _ ----", "  /  | |__d]", " LJ--|o  o|", "   /  __   n", "  L  /??`__U", "   \\,D"],
    ] },
    OriginalArt { key: "add_mario.mario_mask", frames: &[
        &["     RRR", "    RRRRRRR", "    ByB Gyyy", "   BB   BBB", "     yyyy", "    B BRRB", "    B BY  R", "    Ryyy   R", "    RRRRRRR", "    BBBBBBBB"],
        &["", "     RRR", "    RRRRRRR", "    ByB Gyyy", "   BB   BBB", "     yyyy", "  yBBBBBByy", "BR R     R", "BBRRR RRR", "     BBBB"],
        &["     RRR", "    RRRRRRR", "    ByB Gyyy", "   BB   BBB", "   B yyyy", "  B  R RBByy", " yyBBRY  YR", "   R  RR   B", "  B  R  RRRB", "   BBB"],
    ] },
    OriginalArt { key: "add_mario.barrel_image", frames: &[
        &["   ___", ", ':/:' ,", "|::/::::|", "|:/:::@:|", " ',___,'"],
        &["   ___", ", ':::' ,", "|:\\:::@:|", "|::\\::::|", " ',_\\_,'"],
        &["   ___", ", ':::' ,", "|:@:::/:|", "|::::/::|", " ',_/_,'"],
        &["   ___", ", ':\\:' ,", "|::::\\::|", "|:@:::\\:|", " ',___,'"],
    ] },
    OriginalArt { key: "add_mario.barrel_mask", frames: &[
        &["   YYY", "Y YyByY Y", "YyyByyyyY", "YyByyyByY", " YYYYYYY"],
        &["   YYY", "Y YyyyY Y", "YyByyyByY", "YyyByyyyY", " YYYBYYY"],
        &["   YYY", "Y YyyyY Y", "YyByyyByY", "YyyyyByyY", " YYYBYYY"],
        &["   YYY", "Y YyByY Y", "YyyyyByyY", "YyByyyByY", " YYYYYYY"],
    ] },
    OriginalArt { key: "add_segway.segway_right", frames: &[
        &["  ,._", " (  }", " ((),", " |__\\\\\\", " (  )?<@]", "  ()??//", "  ||_//"],
    ] },
    OriginalArt { key: "add_segway.mask_right", frames: &[
        &["  RRR", " K  y", " BBBB", " BBBBB", " y  y www", "  yy  ww", "  yyKww"],
    ] },
    OriginalArt { key: "add_segway.segway_left", frames: &[
        &["    _.,", "    {  )", "    ,())", "   //__|", "[@> (  )", " \\\\\\  ()", "  \\\\\\_||"],
    ] },
    OriginalArt { key: "add_segway.mask_left", frames: &[
        &["    RRR", "    y  K", "    BBBB", "   BBBBB", "www y  y", " ww  yy", "  wwKyy"],
    ] },
    OriginalArt { key: "add_segway.wheel", frames: &[
        &["  /\\  \\", " |  o  |", "  \\__\\/"],
        &["  /  /\\", " |  o  |", "  \\/__/"],
    ] },
    OriginalArt { key: "add_segway.wheel_mask", frames: &[
        &["  Kw  K", " K  w  K", "  KKKwK"],
        &["  K  wK", " K  w  K", "  KwKKK"],
    ] },
    OriginalArt { key: "add_copter.helicopter_left", frames: &[
        &["", "  -.,_", "      `'-.,_   _", "            `'-+-.,_", "          ___ /^^[__`'-.,_?????????_", "         /|^+----+   |#___`'-_____//", "       ( -+ |____|   _______-----+/", "        ==_________--'????????????\\", "          ~_|___|__"],
        &["", "", "               _", "---------------+---------------", "          ___ /^^[___??????????????_", "         /|^+----+   |#___________//", "       ( -+ |____|   _______-----+/", "        ==_________--'????????????\\", "          ~_|___|__"],
        &["", "                         _,.-", "               _   _,.-'`", "           _,.-+-'`", "     _,.-'`__ /^^[___??????????????_", "  -'`????/|^+----+   |#___________//", "       ( -+ |____|   _______-----+/", "        ==_________--'????????????\\", "          ~_|___|__"],
        &["                 //", "                //", "               //", "               +", "          ___//^^[___??????????????_", "         /|^//---+   |#___________//", "       ( -+//____|   _______-----+/", "        ==_________--'????????????\\", "          ~_|___|__"],
        &["           \\\\\\", "            \\\\\\  ", "             \\\\\\", "               + ", "          ___ /^\\\\\\___??????????????_", "         /|^+----\\\\\\  |#___________//", "       ( -+ |____|\\\\\\ _______-----+/", "        ==_________--'????????????\\", "          ~_|___|__"],
    ] },
    OriginalArt { key: "add_copter.mask_left", frames: &[
        &["", "  KKKK", "      KKKKKK   w", "            KKKwKKKK", "          GGG GGGGGGKKKKKK         G", "         ccGgggggg   GKGGGKKKGGGGGGG", "       G cc gggggg   GGGGGGGGGGGGwG", "        ccGGGGGGGGGGGG            G", "          wwwwwwwww"],
        &["", "", "               w", "KKKKKKKKKKKKKKKwKKKKKKKKKKKKKKK", "          GGG GGGGGGG              G", "         ccGgggggg   GKGGGGGGGGGGGGG", "       G cc gggggg   GGGGGGGGGGGGwG", "        ccGGGGGGGGGGGG            G", "          wwwwwwwww"],
        &["", "                         KKKK", "               w   KKKKKK", "           KKKKwKKK", "     KKKKKKGG GGGGGGG              G", "  KKK    ccGgggggg   GKGGGGGGGGGGGGG", "       G cc gggggg   GGGGGGGGGGGGwG", "        ccGGGGGGGGGGGG            G", "          wwwwwwwww"],
        &["                 KK", "                KK", "               KK", "               w", "          GGGKKGGGGGG              G", "         ccGKKgggg   GKGGGGGGGGGGGGG", "       G ccKKggggg   GGGGGGGGGGGGwG", "        ccGGGGGGGGGGGG            G", "          wwwwwwwww"],
        &["           KK", "            KK", "             KK", "               w", "          GGG GGKKGGG              G", "         ccGgggggKK  GKGGGGGGGGGGGGG", "       G cc ggggggKK GGGGGGGGGGGGwG", "        ccGGGGGGGGGGGG            G", "          wwwwwwwww"],
    ] },
    OriginalArt { key: "add_copter.helicopter_right", frames: &[
        &["", "                              _,.-", "                    _   _,.-'`", "                _,.-+-'`", "_?????????_,.-'`__]^^\\ ___", "\\\\\\_____-'`___#|   +----+^|\\", " \\+-----_______   |____| +- )", " /????????????`--_________==", "                 __|___|_~"],
        &["", "", "                    _", "     ---------------+---------------", "_??????????????___]^^\\ ___", "\\\\\\___________#|   +----+^|\\", " \\+-----_______   |____| +- )", " /????????????`--_________==", "                 __|___|_~"],
        &["", "       -.,_", "           `'-.,_   _", "                 `'-+-.,_", "_??????????????___]^^\\ __`'-.,_", "\\\\\\___________#|   +----+^|\\   `'-", " \\+-----_______   |____| +- )", " /????????????`--_________==", "                  __|___|_~"],
        &["                 \\\\\\", "                  \\\\\\", "                   \\\\\\", "                    +", "_??????????????___]^^\\\\\\___", "\\\\\\___________#|   +---\\\\\\^|\\", " \\+-----_______   |____\\\\\\+- )", " /????????????`--_________==", "                 __|___|_~"],
        &["                       //", "                      //", "                     //", "                    +", "_??????????????___//^\\ ___", "\\\\\\___________#|  //----+^|\\", " \\+-----_______ //|____| +- )", " /????????????`--_________==", "                  __|___|_~"],
    ] },
    OriginalArt { key: "add_copter.mask_right", frames: &[
        &["", "                              KKKK", "                    w   KKKKKK", "                KKKKwKKK", "G         KKKKKKGGGGGG GGG", "GGGGGGGKKKGGGKG   ggggggGcc", " GwGGGGGGGGGGGG   gggggg cc G", " G            GGGGGGGGGGGGcc", "                 wwwwwwwww"],
        &["", "", "                    w", "     KKKKKKKKKKKKKKKwKKKKKKKKKKKKKKK", "G              GGGGGGG GGG", "GGGGGGGGGGGGGKG   ggggggGcc", " GwGGGGGGGGGGGG   gggggg cc G", " G            GGGGGGGGGGGGcc", "                 wwwwwwwww"],
        &["", "       KKKK", "           KKKKKK   w", "                 KKKwKKKK", "G              GGGGGGG GGKKKKKK", "GGGGGGGGGGGGGKG   ggggggGcc    KKK", " GwGGGGGGGGGGGG   gggggg cc G", " G            GGGGGGGGGGGGcc", "                 wwwwwwwww"],
        &["                 KK", "                  KK", "                   KK", "                    w", "G              GGGGGGKKGGG", "GGGGGGGGGGGGGKG   ggggKKGcc", " GwGGGGGGGGGGGG   gggggKKcc G", " G            GGGGGGGGGGGGcc", "                 wwwwwwwww"],
        &["                       KK", "                      KK", "                     KK", "                    w", "G              GGGKKGG GGG", "GGGGGGGGGGGGGKG  KKgggggGcc", " GwGGGGGGGGGGGG KKgggggg cc G", " G            GGGGGGGGGGGGcc", "                 wwwwwwwww"],
    ] },
    OriginalArt { key: "add_scooter.scooter_right", frames: &[
        &["       _", "      (_\\", "      / \\", " `== / /\\=,_", "  ;--==\\\\\\??\\\\\\o", "  /____//__/__\\", "@=`(0)     (0)"],
        &["       _", "      (_\\", "      / \\", " `== / /\\=,_", "  ;--==\\\\\\??\\\\\\o", "  /____//__/__\\", "  `(0)     (0)"],
    ] },
    OriginalArt { key: "add_scooter.mask_right", frames: &[
        &["       B", "      BBw", "      Y Y", " RRR Y YYYRR", "  RRRKKbb  RRW", "  RRRRRbbRRRRRR", "wwRKwK     KwK"],
    ] },
    OriginalArt { key: "add_scooter.scooter_left", frames: &[
        &["       _", "      /_)", "      / \\", "   _,=/\\ \\ =='", " o//??//==--;", "/__\\__\\\\\\____\\", " (0)     (0)'=@"],
        &["       _", "      /_)", "      / \\", "   _,=/\\ \\ =='", " o//??//==--;", "/__\\__\\\\\\____\\", " (0)     (0)'"],
    ] },
    OriginalArt { key: "add_scooter.mask_left", frames: &[
        &["       B", "      wBB", "      Y Y", "   RRYYY Y RRR", " WRR  bbKKRRR", "RRRRRRbbRRRRR", " KwK     KwKRww"],
    ] },
    OriginalArt { key: "add_knight.knight_top_right", frames: &[
        &["       ,;~;,", "           /\\_", "          (  /", "          ((),?????;,;", "          |  \\\\\\??,;;'(", "      __ _(  )'~;;'   \\", "    /'  '\\'()/~' \\ /'\\.)", " ,;(      )||     |", ",;' \\    /-(.;,   )"],
    ] },
    OriginalArt { key: "add_knight.mask_top_right", frames: &[
        &["       RRRRR ", "           WWW", "          W  W", "          WWWW     yYy", "          W  WW  YYYYy", "      yy BW  WWBYYY   y", "    yy  yBBWWBBB y yyyyy", " YYy      BWW     y", "YYY y    BBWWWW   y"],
    ] },
    OriginalArt { key: "add_knight.knight_top_left", frames: &[
        &["           ,;~;,", "          _/\\", "          \\  )", "  ;,;?????,())", "  )`;;,??//  |", " /   `;;~`(  )_ __", "(./`\\ / `~\\()`/`  `\\", "     |     ||(      );,", "     (   ,;.)-\\    / `;,"],
    ] },
    OriginalArt { key: "add_knight.mask_top_left", frames: &[
        &["            RRRRR", "          WWW", "          W  W", "  yYy     WWWW", "  yYYYY  WW  W", " y   YYYBWW  WB yy", "yyyyy y BBBWWBBy  yy", "     y     WWB      yYY", "     y   WWWWBB    y YYY"],
    ] },
    OriginalArt { key: "add_knight.knight_left", frames: &[
        &["      |\\ (??????|\\ (", "     /_)||?????/_)||", "       /_)???????/_)"],
        &["     //\\ (?????//?\\ (", "    /_)?\\\\\\????/_)??\\\\\\", "        /_)????????/_)"],
        &["      |\\ (??????|\\ (", "     /_)||?????/_)||", "       /_)???????/_)"],
        &["       \\ /\\\\\\?????\\ /\\\\\\", "       //?/_)????//?/_)", "      /_)???????/_)"],
    ] },
    OriginalArt { key: "add_knight.knight_right", frames: &[
        &["     ) /|??????) /|", "     ||(_\\?????||(_\\", "     (_\\???????(_\\"],
        &["    ) /?\\\\\\?????) /\\\\\\", "    //??(_\\????//?(_\\", "   (_\\????????(_\\"],
        &["     ) /|??????) /|", "     ||(_\\?????||(_\\", "     (_\\???????(_\\"],
        &["   //\\ /?????//\\ /", "  (_\\?\\\\\\????(_\\?\\\\\\", "      (_\\???????(_\\"],
    ] },
    OriginalArt { key: "add_knight.mask_right", frames: &[
        &["     y yy      y yy", "     yyKKK     yyKKK", "     www       www"],
        &["    y y yy     y yyy", "    yy  KKK    yy KKK", "   www        www"],
        &["     y yy      y yy", "     yyKKK     yyKKK", "     www       www"],
        &["   yyy y     yyy y", "  KKK yy    KKK yy", "      www       www"],
    ] },
    OriginalArt { key: "add_knight.mask_left", frames: &[
        &["      yy y      yy y", "     KKKyy     KKKyy", "       www       www"],
        &["     yyy y     yy y y", "    KKK yy    KKK  yy", "        www        www"],
        &["      yy y      yy y", "     KKKyy     KKKyy", "       www       www"],
        &["       y yyy     y yyy", "       yy KKK    yy KKK", "      www       www"],
    ] },
    OriginalArt { key: "add_elephant.elephant_top_right", frames: &[
        &["          __     __", "         /  \\~~~/  \\", "   ,----(     ..    )", "  /      \\__     __/", " /|         (\\  |("],
    ] },
    OriginalArt { key: "add_elephant.mask_top_right", frames: &[
        &["", "", "              BB", "", "            W    W", ""],
    ] },
    OriginalArt { key: "add_elephant.elephant_top_left", frames: &[
        &["  __     __", " /  \\~~~/  \\", "(    ..     )----,", " \\__     __/      \\", "   )|  /)         |\\\\"],
    ] },
    OriginalArt { key: "add_elephant.mask_top_left", frames: &[
        &["", "", "     BB", "", "   W    W", ""],
    ] },
    OriginalArt { key: "add_elephant.elephant_left", frames: &[
        &["    | /\\  /___\\   / ^", "     \"-|__|   |__|"],
        &["    | //  /___\\   / ^", "     \"/__/-' '-\\__\\"],
        &["    | /\\  /___\\   / ^", "     \"-|__|   |__|"],
        &["    | /\\  \\___\\   / ^", "     \"-'\\__\\  /__/-'"],
    ] },
    OriginalArt { key: "add_elephant.elephant_right", frames: &[
        &["^ \\   /___\\  /\\ |", "   |__|   |__|-\""],
        &["^ \\   /___\\  \\\\\\ |", "  /__/-' '-\\__\\\""],
        &["^ \\   /___\\  /\\ |", "   |__|   |__|-\""],
        &["^ \\   /___/  /\\ |", " '-\\__\\  /__/'-\""],
    ] },
    OriginalArt { key: "add_elephant.mask_right", frames: &[
        &["              K"],
        &["      KK KK"],
        &["              K"],
        &[" KK          KK"],
    ] },
    OriginalArt { key: "add_elephant.mask_left", frames: &[
        &["      K"],
        &["          KK KK"],
        &["      K"],
        &["      KK          KK"],
    ] },
    OriginalArt { key: "add_snail.snail", frames: &[
        &["    .----.???@???@", "   / .-\"-.`.??\\v/", "   | | '\\ \\ \\_/ )", " ,-\\ `-.' /.'  /", "'---`----'----'"],
        &["     .----.????@???@", "    / .-\"-.`.???\\v/", "    | | '\\ \\ \\__/ )", " ,--\\ `-.' /.'   /", "'----`----'-----'"],
        &["      .----.?????@???@", "     / .-\"-.`.????\\v/", "     | | '\\ \\ \\___/ )", " ,---\\ `-.' /.'    /", "'-----`----'------'"],
        &["      .----.", "     / .-\"-.`.????@???@", "     | | '\\ \\ \\____\\v/", " ,---\\ `-.' /.'       )", "'-----`----'-------'`"],
    ] },
    OriginalArt { key: "add_snail.mask", frames: &[
        &["             w   w", "              www", "             yy y", " yy            y", "yyyy      yyyyy"],
        &["               w   w", "                www", "              yyy y", " yyy             y", "yyyyy      yyyyyy"],
        &["                 w   w", "                  www", "               yyyy y", " yyyy              y", "yyyyyy      yyyyyyy"],
        &["", "                  w   w", "               yyyywww", " yyyy                 y", "yyyyyy      yyyyyyyyy"],
    ] },
    OriginalArt { key: "add_rocket.rocket", frames: &[
        &["        ^", "      /   \\", "     |     |", "   \" |     | \"", "  | ||     || |", "  | || ,^. || |", "  |_|| | | ||_|", "  | ||,|_|.|| |", "  |_|/ |_| \\|_|", "  | /  |_|  \\ |", "  |(___|||___)|", "  /_\\??^^^??/_\\", "", ""],
        &["        ^", "      /   \\", "     |     |", "   \" |     | \"", "  | ||     || |", "  | || ,^. || |", "  |_|| | | ||_|", "  | ||,|_|.|| |", "  |_|/ |_| \\|_|", "  | /  |_|  \\ |", "  |(___|||___)|", "  /_\\??^^^??/_\\", "  /|\\???????/|\\", " /|||\\?????/|||\\"],
        &["        ^", "      /   \\", "     |     |", "   \" |     | \"", "  | ||     || |", "  | || ,^. || |", "  |_|| | | ||_|", "  | ||,|_|.|| |", "  |_|/ |_| \\|_|", "  | /  |_|  \\ |", "  |(___|||___)|", "  /_\\??^^^??/_\\", " /|||\\?????/|||\\", "/|||||\\???/|||||\\"],
    ] },
    OriginalArt { key: "add_rocket.mask", frames: &[
        &["        y", "      y   y", "     y     y", "   w y     y w", "  w wy     yw w", "  w wy KKK yw w", "  wwwy W W ywww", "  w wyWWWWWyw w", "  wwwW WWW Wwww", "  w W  WWW  W w", "  wWWWWWWWWWWWw", "  www  KKK  www", "", ""],
        &["        y", "      y   y", "     y     y", "   w y     y w", "  w wy     yw w", "  w wy KKK yw w", "  wwwy W W ywww", "  w wyWWWWWyw w", "  wwwW WWW Wwww", "  w W  WWW  W w", "  wWWWWWWWWWWWw", "  www  KKK  www", "  RYR       RYR ", " RRRRR     RRRRR"],
        &["        y", "      y   y", "     y     y", "   w y     y w", "  w wy     yw w", "  w wy KKK yw w", "  wwwy W W ywww", "  w wyWWWWWyw w", "  wwwW WWW Wwww", "  w W  WWW  W w", "  wWWWWWWWWWWWw", "  www  KKK  www", " RYYYR     RYYYR", "RRRYRRR   RRRYRRR"],
    ] },
    OriginalArt { key: "add_car.cars", frames: &[
        &["  ______", " /|_||_\\`.__", "(   _    _ _\\", "=`-(_)--(_)-'"],
        &["     ______", " __.'/_||_|\\", "/_ _    _   )", "`-(_)--(_)-'="],
        &[" _/\\______\\\\\\__", "/ ,-. -|-  ,-.`-.", "`( o )----( o )-'", "  `-'??????`-'"],
        &["   __//______/\\_", ".-'.-,  -|- .-, \\", "`-( o )----( o )'", "   `-'??????`-'"],
        &[" __", "|  `-----------------------.", "|.---. .---. .---. .---. _ |\\", "||___| |___| |___| |___||||L|", "|=======================|||=|", "[___/(O)|__________/(O)||L|_]"],
        &["                          __", " .-----------------------'  |", "/| _ .---. .---. .---. .---.|", "|j||||___| |___| |___| |___||", "|=|||=======================|", "[_|j||(O)\\__________|(O)\\___]"],
    ] },
    OriginalArt { key: "add_car.mask", frames: &[
        &["  rrrrrr", " rwwwwwwrrrr", "r   K    K rr", "KrrKKKrrKKKrr"],
        &["     rrrrrr", " rrrrwwwwwwr", "rr K    K   r", "rrKKKrrKKKrrK"],
        &[" bbbbbbbbbwwbb", "b KKK bbb  KKKbbb", "bK w KbbbbK w Kbb", "  KKK      KKK"],
        &["   bbwwbbbbbbbbb", "bbbKKK  bbb KKK b", "bbK w KbbbbK w Kb", "   KKK      KKK"],
        &[" cc ", "c  ccccccccccccccccccccccccc", "cwwwww wwwww wwwww wwwww w cc", "cwwwww wwwww wwwww wwwwwwwwcc", "crrrrrrrrrrrrrrrrrrrrrrrwwwrc", "wccccKwKccccccccccccKwKcwwwcw"],
        &["                          cc", " ccccccccccccccccccccccccc  c", "cc w wwwww wwwww wwwww wwwwwc", "ccwwwwwwww wwwww wwwww wwwwwc", "crwwwrrrrrrrrrrrrrrrrrrrrrrrc", "wcwwwcKwKccccccccccccKwKccccw"],
    ] },
    OriginalArt { key: "add_ducks.ducks", frames: &[
        &["                             ,~~.", "                            (  9 )-_,", "                       (\\___ )=='-'", "                        \\ .   ) )", "    _???????_???????_????\\ `-' /", " __cccc??__bbbb??__aaaa???`~A-'", "\\___)???\\___)???\\___)??????BBBBB"],
    ] },
    OriginalArt { key: "add_ducks.mask", frames: &[
        &["                             GGGG", "                            G  B Gyyy", "                       wwwww wWWGyy", "                        w w   K K", "    Y       Y       Y    w www K", " YYYBYy  YYYBYy  YYYBYy   wwyKK", "YYYYY   YYYYY   YYYYY      yyyyy"],
    ] },
    OriginalArt { key: "add_rabbit.rabbit", frames: &[
        &["    /|?|\\", "   ( |-| )", "    ) \" (", "   (>(Y)<)", "    )   (", "   /     \\", "  ( (m|m) )", ",-.),___.(,-.", "`---'???`---'"],
        &["    /\\/|", "    \\ \\|", "     ) .\\", "    (  >_o", "     ) (", "    / < \\", "  *(   \"/", "    . ,-.", "    `---'"],
        &["    /|?|\\", "   ( |-| )", "    )   (", "   (     )", "    )   (", "   /     \\", "  (  (*)  )", ",-.) ___ (,-.", "`---'???`---'"],
        &["    |\\/\\", "    |/ /", "   /. (", "  o_<  )", "    ) (", "   / > \\", "   \\\"   )*", "   ,-. ,", "   `---'"],
    ] },
    OriginalArt { key: "add_rabbit.mask", frames: &[
        &["", "", "      c", "    wRRRw", "", "", "", "", ""],
        &["", "", "       c", "       w R", "", "", "", "", ""],
        &["", "", "", "", "", "", "", "", ""],
        &["", "", "    c", "  R w", "", "", "", "", ""],
    ] },
    OriginalArt { key: "add_turtle.turtle", frames: &[
        &["", "", "", "", "", "", "      .----", "   .-'     '\\", "  /          \\???--.", "<'            |-' o '", "  '-.______.-' ----'", "  /_/???????\\_\\"],
        &["", "", "", "", "", "", "      .----", "   .-'     '\\", "  /          \\???--.", "<'            |-' o '", "  '-.______.-' ----'", "    /_/???\\_\\"],
        &["      _", "    0/ \\0", "    /___\\", "    \\___/", "      H", "<^   /v\\   ^>", " \\\\\\/  |  \\//", "  | --|-- |", "  |   |   |", "  \\ --|-- /", "   \\__|__/", "    V   V"],
        &["      _", "    0/ \\0", "    /___\\", "    \\___/", "      H", "<^  /v\\    ^>", " \\/  |  \\ //", " | --|-- |", " |   |   |", " \\ --|-- /", "  \\__|__/", "    V   V"],
        &["      _", "    0/ \\0", "    /___\\", "    \\_\"_/", "      H", "<^    /v\\  ^>", " \\\\\\ /  |  \\/", "   | --|-- |", "   |   |   |", "   \\ --|-- /", "    \\__|__/", "    V   V"],
    ] },
    OriginalArt { key: "add_turtle.turtle_mask", frames: &[
        &["", "", "", "", "", "", "      ggggg", "   ggg     gg", "  g          g   GGG", "gg            gGG W G", "  gggggggggggg GGGGG", "  GGG       GGG"],
        &["", "", "", "", "", "", "      ggggg", "   ggg     gg", "  g          g   GGG", "gg            gGG W G", "  gggggggggggg GGGGG", "    GGG   GGG"],
        &["      G", "    WG GW", "    GGGGG", "    GGGGG", "      G", "GG   ggg   GG", " GGg  g  gGG", "  g ggggg g", "  g   g   g", "  g ggggg g", "   ggggggg", "    G   G"],
        &["      G", "    WG GW", "    GGGGG", "    GGGGG", "      G", "GG  ggg    GG", " Gg  g  g GG", " g ggggg g", " g   g   g", " g ggggg g", "  ggggggg", "    G   G"],
        &["      G", "    WG GW", "    GGGGG", "    GGRGG", "      G", "GG    ggg  GG", " GG g  g  gG", "   g ggggg g", "   g   g   g", "   g ggggg g", "    ggggggg", "    G   G"],
    ] },
    OriginalArt { key: "add_bird.bird", frames: &[
        &["---. .-. .---", "  --\\'v'/--", "     \\ /", "     \" \""],
        &[" .-. .-. .-.", "/ '-\\'v'/-' \\", "     \\ /", "     \" \""],
        &["   . .-. .", "  /'\\'v'/`\\", " / ''\\ /`` \\", "     \" \""],
        &["     .-.", "    /'v'\\", "   (/   \\)", "     \" \""],
    ] },
    OriginalArt { key: "add_bird.bird_mask", frames: &[
        &["BBBB BBB BBBB", "  BBBWYWBBB", "     B B", "     Y Y"],
        &[" BBB BBB BBB", "B BBBWYWBBB B", "     B B", "     Y Y"],
        &["   B BBB B", "  BBBWYWBBB", " B BBB BBB B", "     Y Y"],
        &["     BBB", "    BWYWB", "   BB   BB", "     Y Y"],
    ] },
    OriginalArt { key: "add_segway.composite_right", frames: &[
        &["  ,._", " (  }", " ((),", " |__\\\\\\", " (  )?<@]", "  ()??//", "  ||_//", "  /\\  \\", " |  o  |", "  \\__\\/"],
        &["  ,._", " (  }", " ((),", " |__\\\\\\", " (  )?<@]", "  ()??//", "  ||_//", "  /  /\\", " |  o  |", "  \\/__/"],
    ] },
    OriginalArt { key: "add_segway.composite_mask_right", frames: &[
        &["  RRR", " K  y", " BBBB", " BBBBB", " y  y www", "  yy  ww", "  yyKww", "  Kw  K", " K  w  K", "  KKKwK"],
        &["  RRR", " K  y", " BBBB", " BBBBB", " y  y www", "  yy  ww", "  yyKww", "  K  wK", " K  w  K", "  KwKKK"],
    ] },
    OriginalArt { key: "add_segway.composite_left", frames: &[
        &["    _.,", "    {  )", "    ,())", "   //__|", "[@> (  )", " \\\\\\  ()", "  \\\\\\_||", "  /\\  \\", " |  o  |", "  \\__\\/"],
        &["    _.,", "    {  )", "    ,())", "   //__|", "[@> (  )", " \\\\\\  ()", "  \\\\\\_||", "  /  /\\", " |  o  |", "  \\/__/"],
    ] },
    OriginalArt { key: "add_segway.composite_mask_left", frames: &[
        &["    RRR", "    y  K", "    BBBB", "   BBBBB", "www y  y", " ww  yy", "  wwKyy", "  Kw  K", " K  w  K", "  KKKwK"],
        &["    RRR", "    y  K", "    BBBB", "   BBBBB", "www y  y", " ww  yy", "  wwKyy", "  K  wK", " K  w  K", "  KwKKK"],
    ] },
    OriginalArt { key: "add_knight.composite_right", frames: &[
        &["       ,;~;,", "           /\\_", "          (  /", "          ((),?????;,;", "          |  \\\\\\??,;;'(", "      __ _(  )'~;;'   \\", "    /'  '\\'()/~' \\ /'\\.)", " ,;(      )||     |", ",;' \\    /-(.;,   )", "     ) /|??????) /|", "     ||(_\\?????||(_\\", "     (_\\???????(_\\"],
        &["       ,;~;,", "           /\\_", "          (  /", "          ((),?????;,;", "          |  \\\\\\??,;;'(", "      __ _(  )'~;;'   \\", "    /'  '\\'()/~' \\ /'\\.)", " ,;(      )||     |", ",;' \\    /-(.;,   )", "    ) /?\\\\\\?????) /\\\\\\", "    //??(_\\????//?(_\\", "   (_\\????????(_\\"],
        &["       ,;~;,", "           /\\_", "          (  /", "          ((),?????;,;", "          |  \\\\\\??,;;'(", "      __ _(  )'~;;'   \\", "    /'  '\\'()/~' \\ /'\\.)", " ,;(      )||     |", ",;' \\    /-(.;,   )", "     ) /|??????) /|", "     ||(_\\?????||(_\\", "     (_\\???????(_\\"],
        &["       ,;~;,", "           /\\_", "          (  /", "          ((),?????;,;", "          |  \\\\\\??,;;'(", "      __ _(  )'~;;'   \\", "    /'  '\\'()/~' \\ /'\\.)", " ,;(      )||     |", ",;' \\    /-(.;,   )", "   //\\ /?????//\\ /", "  (_\\?\\\\\\????(_\\?\\\\\\", "      (_\\???????(_\\"],
    ] },
    OriginalArt { key: "add_knight.composite_mask_right", frames: &[
        &["       RRRRR ", "           WWW", "          W  W", "          WWWW     yYy", "          W  WW  YYYYy", "      yy BW  WWBYYY   y", "    yy  yBBWWBBB y yyyyy", " YYy      BWW     y", "YYY y    BBWWWW   y", "     y yy      y yy", "     yyKKK     yyKKK", "     www       www"],
        &["       RRRRR ", "           WWW", "          W  W", "          WWWW     yYy", "          W  WW  YYYYy", "      yy BW  WWBYYY   y", "    yy  yBBWWBBB y yyyyy", " YYy      BWW     y", "YYY y    BBWWWW   y", "    y y yy     y yyy", "    yy  KKK    yy KKK", "   www        www"],
        &["       RRRRR ", "           WWW", "          W  W", "          WWWW     yYy", "          W  WW  YYYYy", "      yy BW  WWBYYY   y", "    yy  yBBWWBBB y yyyyy", " YYy      BWW     y", "YYY y    BBWWWW   y", "     y yy      y yy", "     yyKKK     yyKKK", "     www       www"],
        &["       RRRRR ", "           WWW", "          W  W", "          WWWW     yYy", "          W  WW  YYYYy", "      yy BW  WWBYYY   y", "    yy  yBBWWBBB y yyyyy", " YYy      BWW     y", "YYY y    BBWWWW   y", "   yyy y     yyy y", "  KKK yy    KKK yy", "      www       www"],
    ] },
    OriginalArt { key: "add_knight.composite_left", frames: &[
        &["           ,;~;,", "          _/\\", "          \\  )", "  ;,;?????,())", "  )`;;,??//  |", " /   `;;~`(  )_ __", "(./`\\ / `~\\()`/`  `\\", "     |     ||(      );,", "     (   ,;.)-\\    / `;,", "      |\\ (??????|\\ (", "     /_)||?????/_)||", "       /_)???????/_)"],
        &["           ,;~;,", "          _/\\", "          \\  )", "  ;,;?????,())", "  )`;;,??//  |", " /   `;;~`(  )_ __", "(./`\\ / `~\\()`/`  `\\", "     |     ||(      );,", "     (   ,;.)-\\    / `;,", "     //\\ (?????//?\\ (", "    /_)?\\\\\\????/_)??\\\\\\", "        /_)????????/_)"],
        &["           ,;~;,", "          _/\\", "          \\  )", "  ;,;?????,())", "  )`;;,??//  |", " /   `;;~`(  )_ __", "(./`\\ / `~\\()`/`  `\\", "     |     ||(      );,", "     (   ,;.)-\\    / `;,", "      |\\ (??????|\\ (", "     /_)||?????/_)||", "       /_)???????/_)"],
        &["           ,;~;,", "          _/\\", "          \\  )", "  ;,;?????,())", "  )`;;,??//  |", " /   `;;~`(  )_ __", "(./`\\ / `~\\()`/`  `\\", "     |     ||(      );,", "     (   ,;.)-\\    / `;,", "       \\ /\\\\\\?????\\ /\\\\\\", "       //?/_)????//?/_)", "      /_)???????/_)"],
    ] },
    OriginalArt { key: "add_knight.composite_mask_left", frames: &[
        &["            RRRRR", "          WWW", "          W  W", "  yYy     WWWW", "  yYYYY  WW  W", " y   YYYBWW  WB yy", "yyyyy y BBBWWBBy  yy", "     y     WWB      yYY", "     y   WWWWBB    y YYY", "      yy y      yy y", "     KKKyy     KKKyy", "       www       www"],
        &["            RRRRR", "          WWW", "          W  W", "  yYy     WWWW", "  yYYYY  WW  W", " y   YYYBWW  WB yy", "yyyyy y BBBWWBBy  yy", "     y     WWB      yYY", "     y   WWWWBB    y YYY", "     yyy y     yy y y", "    KKK yy    KKK  yy", "        www        www"],
        &["            RRRRR", "          WWW", "          W  W", "  yYy     WWWW", "  yYYYY  WW  W", " y   YYYBWW  WB yy", "yyyyy y BBBWWBBy  yy", "     y     WWB      yYY", "     y   WWWWBB    y YYY", "      yy y      yy y", "     KKKyy     KKKyy", "       www       www"],
        &["            RRRRR", "          WWW", "          W  W", "  yYy     WWWW", "  yYYYY  WW  W", " y   YYYBWW  WB yy", "yyyyy y BBBWWBBy  yy", "     y     WWB      yYY", "     y   WWWWBB    y YYY", "       y yyy     y yyy", "       yy KKK    yy KKK", "      www       www"],
    ] },
    OriginalArt { key: "add_elephant.composite_right", frames: &[
        &["          __     __", "         /  \\~~~/  \\", "   ,----(     ..    )", "  /      \\__     __/", " /|         (\\  |(", "^ \\   /___\\  /\\ |", "   |__|   |__|-\""],
        &["          __     __", "         /  \\~~~/  \\", "   ,----(     ..    )", "  /      \\__     __/", " /|         (\\  |(", "^ \\   /___\\  \\\\\\ |", "  /__/-' '-\\__\\\""],
        &["          __     __", "         /  \\~~~/  \\", "   ,----(     ..    )", "  /      \\__     __/", " /|         (\\  |(", "^ \\   /___\\  /\\ |", "   |__|   |__|-\""],
        &["          __     __", "         /  \\~~~/  \\", "   ,----(     ..    )", "  /      \\__     __/", " /|         (\\  |(", "^ \\   /___/  /\\ |", " '-\\__\\  /__/'-\""],
    ] },
    OriginalArt { key: "add_elephant.composite_mask_right", frames: &[
        &["", "", "              BB", "", "            W    W", "", "              K"],
        &["", "", "              BB", "", "            W    W", "", "      KK KK"],
        &["", "", "              BB", "", "            W    W", "", "              K"],
        &["", "", "              BB", "", "            W    W", "", " KK          KK"],
    ] },
    OriginalArt { key: "add_elephant.composite_left", frames: &[
        &["  __     __", " /  \\~~~/  \\", "(    ..     )----,", " \\__     __/      \\", "   )|  /)         |\\\\", "    | /\\  /___\\   / ^", "     \"-|__|   |__|"],
        &["  __     __", " /  \\~~~/  \\", "(    ..     )----,", " \\__     __/      \\", "   )|  /)         |\\\\", "    | //  /___\\   / ^", "     \"/__/-' '-\\__\\"],
        &["  __     __", " /  \\~~~/  \\", "(    ..     )----,", " \\__     __/      \\", "   )|  /)         |\\\\", "    | /\\  /___\\   / ^", "     \"-|__|   |__|"],
        &["  __     __", " /  \\~~~/  \\", "(    ..     )----,", " \\__     __/      \\", "   )|  /)         |\\\\", "    | /\\  \\___\\   / ^", "     \"-'\\__\\  /__/-'"],
    ] },
    OriginalArt { key: "add_elephant.composite_mask_left", frames: &[
        &["", "", "     BB", "", "   W    W", "", "      K"],
        &["", "", "     BB", "", "   W    W", "", "          KK KK"],
        &["", "", "     BB", "", "   W    W", "", "      K"],
        &["", "", "     BB", "", "   W    W", "", "      KK          KK"],
    ] },
    OriginalArt { key: "add_tree.tree_apple", frames: &[
        &["", "", "", "", "", "", "", "", "", "", "      ,", "     ()"],
        &["", "", "", "", "", "", "", "", "", "", "", "    .-'-."],
        &["", "", "", "", "", "", "", "", "     <|", "      |>", "      |", "   .-' '-."],
        &["", "", "", "", "", "    , ,-", "     \\  } ,", "    {    /", "     \\  .-", "      ||", "      ||", "   .-'  '-."],
        &["", "", "       -", "    ,-' }", "   {     -,", "  {        }", "   -,       }", "    {\\   ,-'", "      | /", "      ||", "      ||", "   .-'  '-."],
        &["     ,-", "    (  }", "  ,^    '),", " (         }", "{           )", " '-.       /,", "  {         }", "   -.    ,-'", "     |  }", "     | |", "     | |", "  .-'   '-."],
        &["     ,-", "    (  }", "  ,^    '),", " ( ()      }", "{      ()   )", " '-.       /,", "  {     ()  }", "   -.    ,-'", "     |  }", "     | |", "     | |", "  .-'   '-."],
        &["     ,-", "    (  }", "  ,^    '),", " (         }", "{           )", " '-.       /,", "  {         }", "   -.    ,-'", "     |  }", "     | |", "     | |", "  .-'   '-."],
        &["", "", "", "     ^   /", "   < ,-'> /", " ^  \\\\\\  ^  ^", "  -,   / /-,", "    \\\\\\  //", "     | |/", "     | |", "     | |", "  .-'   '-."],
        &["", "", "", "", "", "", "", "", "", "      _", "     | |", "  .-'   '-."],
    ] },
    OriginalArt { key: "add_tree.tree_mask_apple", frames: &[
        &["", "", "", "", "", "", "", "", "", "", "      G", "     RR"],
        &["", "", "", "", "", "", "", "", "", "", "", "    KKGKK"],
        &["", "", "", "", "", "", "", "", "     GK", "      KG", "      K", "   KKK KKK"],
        &["", "", "", "", "", "    G GG", "     g  G G", "    G    g", "     g  gG", "      KK", "      KK", "   KKK  KKK"],
        &["", "", "       G", "    GGG G", "   G     GG", "  G        G", "   GG       G", "    GG   GGG", "      K G", "      KK", "      KK", "   KKK  KKK"],
        &["     GG", "    G  G", "  GG    GGG", " G         G", "G           G", " GGG       GG", "  G         G", "   GG    GGG", "     K  G", "     K K", "     K K", "  KKK   KKK"],
        &["     GG", "    G  G", "  GG    GGG", " G RR      G", "G      RR   G", " GGG       GG", "  G     RR  G", "   GG    GGG", "     K  G", "     K K", "     K K", "  KKK   KKK"],
        &["     GG", "    G  G", "  GG    GGG", " G         G", "G           G", " GGG       GG", "  G         G", "   GG    GGG", "     K  G", "     K K", "     K K", "  KKK   KKK"],
        &["", "", "", "     y   y", "   y yyyK K", " y  KK  y  y", "  yy   K Kyy", "    KK  KK", "     K KK", "     K K", "     K K", "  KKK   KKK"],
        &["", "", "", "", "", "", "", "", "", "      K", "     K K", "  KKK   KKK"],
    ] },
    OriginalArt { key: "add_tree.tree_cherry", frames: &[
        &["", "", "", "", "", "", "", "", "", "", "      ,", "     oo"],
        &["", "", "", "", "", "", "", "", "", "", "", "    .-'-."],
        &["", "", "", "", "", "", "", "", "     <|", "      |>", "      |", "   .-' '-."],
        &["", "", "", "", "", "    , ,-", "     \\  } ,", "    {    /", "     \\  .-", "      ||", "      ||", "   .-'  '-."],
        &["", "", "       -", "    ,-' }", "   {     -,", "  {        }", "   -,       }", "    {\\   ,-'", "      | /", "      ||", "      ||", "   .-'  '-."],
        &["     ,-", "    (  }", "  ,^    '),", " (         }", "{           )", " '-.       /,", "  {         }", "   -.    ,-'", "     |  }", "     | |", "     | |", "  .-'   '-."],
        &["     ,-", "    (  }", "  ,^    '),", " ( oo      }", "{      oo   )", " '-.       /,", "  {     oo  }", "   -.    ,-'", "     |  }", "     | |", "     | |", "  .-'   '-."],
        &["     ,-", "    (  }", "  ,^    '),", " (         }", "{           )", " '-.       /,", "  {         }", "   -.    ,-'", "     |  }", "     | |", "     | |", "  .-'   '-."],
        &["", "", "", "     ^   /", "   < ,-'> /", " ^  \\\\\\  ^  ^", "  -,   / /-,", "    \\\\\\  //", "     | |/", "     | |", "     | |", "  .-'   '-."],
        &["", "", "", "", "", "", "", "", "", "      _", "     | |", "  .-'   '-."],
    ] },
    OriginalArt { key: "add_tree.tree_mask_cherry", frames: &[
        &["", "", "", "", "", "", "", "", "", "", "      G", "     RR"],
        &["", "", "", "", "", "", "", "", "", "", "", "    KKGKK"],
        &["", "", "", "", "", "", "", "", "     GK", "      KG", "      K", "   KKK KKK"],
        &["", "", "", "", "", "    G GG", "     g  G G", "    G    g", "     g  gG", "      KK", "      KK", "   KKK  KKK"],
        &["", "", "       G", "    GGG G", "   G     GG", "  G        G", "   GG       G", "    GG   GGG", "      K G", "      KK", "      KK", "   KKK  KKK"],
        &["     GG", "    G  G", "  GG    GGG", " G         G", "G           G", " GGG       GG", "  G         G", "   GG    GGG", "     K  G", "     K K", "     K K", "  KKK   KKK"],
        &["     GG", "    G  G", "  GG    GGG", " G RR      G", "G      RR   G", " GGG       GG", "  G     RR  G", "   GG    GGG", "     K  G", "     K K", "     K K", "  KKK   KKK"],
        &["     GG", "    G  G", "  GG    GGG", " G         G", "G           G", " GGG       GG", "  G         G", "   GG    GGG", "     K  G", "     K K", "     K K", "  KKK   KKK"],
        &["", "", "", "     y   y", "   y yyyK K", " y  KK  y  y", "  yy   K Kyy", "    KK  KK", "     K KK", "     K K", "     K K", "  KKK   KKK"],
        &["", "", "", "", "", "", "", "", "", "      K", "     K K", "  KKK   KKK"],
    ] },
    OriginalArt { key: "add_tree.tree_lemon", frames: &[
        &["", "", "", "", "", "", "", "", "", "", "      ,", "     {}"],
        &["", "", "", "", "", "", "", "", "", "", "", "    .-'-."],
        &["", "", "", "", "", "", "", "", "     <|", "      |>", "      |", "   .-' '-."],
        &["", "", "", "", "", "    , ,-", "     \\  } ,", "    {    /", "     \\  .-", "      ||", "      ||", "   .-'  '-."],
        &["", "", "       -", "    ,-' }", "   {     -,", "  {        }", "   -,       }", "    {\\   ,-'", "      | /", "      ||", "      ||", "   .-'  '-."],
        &["     ,-", "    (  }", "  ,^    '),", " (         }", "{           )", " '-.       /,", "  {         }", "   -.    ,-'", "     |  }", "     | |", "     | |", "  .-'   '-."],
        &["     ,-", "    (  }", "  ,^    '),", " ( {}      }", "{      {}   )", " '-.       /,", "  {     {}  }", "   -.    ,-'", "     |  }", "     | |", "     | |", "  .-'   '-."],
        &["     ,-", "    (  }", "  ,^    '),", " (         }", "{           )", " '-.       /,", "  {         }", "   -.    ,-'", "     |  }", "     | |", "     | |", "  .-'   '-."],
        &["", "", "", "     ^   /", "   < ,-'> /", " ^  \\\\\\  ^  ^", "  -,   / /-,", "    \\\\\\  //", "     | |/", "     | |", "     | |", "  .-'   '-."],
        &["", "", "", "", "", "", "", "", "", "      _", "     | |", "  .-'   '-."],
    ] },
    OriginalArt { key: "add_tree.tree_mask_lemon", frames: &[
        &["", "", "", "", "", "", "", "", "", "", "      G", "     YY"],
        &["", "", "", "", "", "", "", "", "", "", "", "    KKGKK"],
        &["", "", "", "", "", "", "", "", "     GK", "      KG", "      K", "   KKK KKK"],
        &["", "", "", "", "", "    G GG", "     g  G G", "    G    g", "     g  gG", "      KK", "      KK", "   KKK  KKK"],
        &["", "", "       G", "    GGG G", "   G     GG", "  G        G", "   GG       G", "    GG   GGG", "      K G", "      KK", "      KK", "   KKK  KKK"],
        &["     GG", "    G  G", "  GG    GGG", " G         G", "G           G", " GGG       GG", "  G         G", "   GG    GGG", "     K  G", "     K K", "     K K", "  KKK   KKK"],
        &["     GG", "    G  G", "  GG    GGG", " G YY      G", "G      YY   G", " GGG       GG", "  G     YY  G", "   GG    GGG", "     K  G", "     K K", "     K K", "  KKK   KKK"],
        &["     GG", "    G  G", "  GG    GGG", " G         G", "G           G", " GGG       GG", "  G         G", "   GG    GGG", "     K  G", "     K K", "     K K", "  KKK   KKK"],
        &["", "", "", "     y   y", "   y yyyK K", " y  KK  y  y", "  yy   K Kyy", "    KK  KK", "     K KK", "     K K", "     K K", "  KKK   KKK"],
        &["", "", "", "", "", "", "", "", "", "      K", "     K K", "  KKK   KKK"],
    ] },
    OriginalArt { key: "add_tree.tree_orange", frames: &[
        &["", "", "", "", "", "", "", "", "", "", "      ,", "     ()"],
        &["", "", "", "", "", "", "", "", "", "", "", "    .-'-."],
        &["", "", "", "", "", "", "", "", "     <|", "      |>", "      |", "   .-' '-."],
        &["", "", "", "", "", "    , ,-", "     \\  } ,", "    {    /", "     \\  .-", "      ||", "      ||", "   .-'  '-."],
        &["", "", "       -", "    ,-' }", "   {     -,", "  {        }", "   -,       }", "    {\\   ,-'", "      | /", "      ||", "      ||", "   .-'  '-."],
        &["     ,-", "    (  }", "  ,^    '),", " (         }", "{           )", " '-.       /,", "  {         }", "   -.    ,-'", "     |  }", "     | |", "     | |", "  .-'   '-."],
        &["     ,-", "    (  }", "  ,^    '),", " ( ()      }", "{      ()   )", " '-.       /,", "  {     ()  }", "   -.    ,-'", "     |  }", "     | |", "     | |", "  .-'   '-."],
        &["     ,-", "    (  }", "  ,^    '),", " (         }", "{           )", " '-.       /,", "  {         }", "   -.    ,-'", "     |  }", "     | |", "     | |", "  .-'   '-."],
        &["", "", "", "     ^   /", "   < ,-'> /", " ^  \\\\\\  ^  ^", "  -,   / /-,", "    \\\\\\  //", "     | |/", "     | |", "     | |", "  .-'   '-."],
        &["", "", "", "", "", "", "", "", "", "      _", "     | |", "  .-'   '-."],
    ] },
    OriginalArt { key: "add_tree.tree_mask_orange", frames: &[
        &["", "", "", "", "", "", "", "", "", "", "      G", "     yy"],
        &["", "", "", "", "", "", "", "", "", "", "", "    KKGKK"],
        &["", "", "", "", "", "", "", "", "     GK", "      KG", "      K", "   KKK KKK"],
        &["", "", "", "", "", "    G GG", "     g  G G", "    G    g", "     g  gG", "      KK", "      KK", "   KKK  KKK"],
        &["", "", "       G", "    GGG G", "   G     GG", "  G        G", "   GG       G", "    GG   GGG", "      K G", "      KK", "      KK", "   KKK  KKK"],
        &["     GG", "    G  G", "  GG    GGG", " G         G", "G           G", " GGG       GG", "  G         G", "   GG    GGG", "     K  G", "     K K", "     K K", "  KKK   KKK"],
        &["     GG", "    G  G", "  GG    GGG", " G yy      G", "G      yy   G", " GGG       GG", "  G     yy  G", "   GG    GGG", "     K  G", "     K K", "     K K", "  KKK   KKK"],
        &["     GG", "    G  G", "  GG    GGG", " G         G", "G           G", " GGG       GG", "  G         G", "   GG    GGG", "     K  G", "     K K", "     K K", "  KKK   KKK"],
        &["", "", "", "     y   y", "   y yyyK K", " y  KK  y  y", "  yy   K Kyy", "    KK  KK", "     K KK", "     K K", "     K K", "  KKK   KKK"],
        &["", "", "", "", "", "", "", "", "", "      K", "     K K", "  KKK   KKK"],
    ] },
    OriginalArt { key: "add_santa.sleigh_left_resolved", frames: &[
        &["                                  ./   /=*", "", "\\/?\\/??\\/??\\/", "  \\/?????\\/", "   \\ ^ ^/", "   (o)(O)--)--------\\.", "   |    |  ||==============((~~~~~~~~~~~~~~~))", "    O__/             ,|??????\\. * * * * * ./", "      ||^||\\.____./||?|????????\\_________/", "      ||?||?????||?||?A??????????||??||", "      <>?<>?????<>?<>????????(___||__||___)"],
        &["                                  ./   /=*", "", "\\/?\\/??\\/??\\/", "  \\/?????\\/", "   \\ ^ ^/", "   (o)(O)--)--------\\.", "   |    |  ||==============((~~~~~~~~~~~~~~~))", "    O__/             ,|??????\\. * * * * * ./", "      ||^||\\.____./||?|????????\\_________/", "      ||?||?????||?||?A??????????||??||", "      <>?<>?????<>?<>????????(___||__||___)"],
        &["                                  ./   /=*", "", "\\/?\\/??\\/??\\/", "  \\/?????\\/", "   \\ ^ ^/", "   (O)(o)--)--------\\.", "   |    |  ||==============((~~~~~~~~~~~~~~~))", "    o__/             ,|??????\\. * * * * * ./", "      ||^||\\.____./||?|????????\\_________/", "      ||?||?????||?||?A??????????||??||", "      <>?<>?????<>?<>????????(___||__||___)"],
        &["                                  ./   /=*", "", "\\/?\\/??\\/??\\/", "  \\/?????\\/", "   \\ ^ ^/", "   (O)(o)--)--------\\.", "   |    |  ||==============((~~~~~~~~~~~~~~~))", "    o__/             ,|??????\\. * * * * * ./", "      ||^||\\.____./||?|????????\\_________/", "      ||?||?????||?||?A??????????||??||", "      <>?<>?????<>?<>????????(___||__||___)"],
    ] },
    OriginalArt { key: "add_santa.sleigh_color_left_resolved", frames: &[
        &["                                  RR   RRW", "", "ww ww  ww  ww", "  ww     ww", "   w    w", "   wgwwgw  K          ", "           KKKKKKKKKKKKKKKKrrrrrrrrrrrrrrrrrrr", "    R                        rr c C r R B rr", "                               rrrrrrrrrrr", "                                 KK  KK", "                             KKKKKKKKKKKKKK"],
        &["                                  RR   RRW", "", "ww ww  ww  ww", "  ww     ww", "   w    w", "   wgwwgw  K          ", "           KKKKKKKKKKKKKKKKrrrrrrrrrrrrrrrrrrr", "    R                        rr c C r R B rr", "                               rrrrrrrrrrr", "                                 KK  KK", "                             KKKKKKKKKKKKKK"],
        &["                                  RR   RRW", "", "ww ww  ww  ww", "  ww     ww", "   w    w", "   wgwwgw  K          ", "           KKKKKKKKKKKKKKKKrrrrrrrrrrrrrrrrrrr", "    r                        rr c C r R B rr", "                               rrrrrrrrrrr", "                                 KK  KK", "                             KKKKKKKKKKKKKK"],
        &["                                  RR   RRW", "", "ww ww  ww  ww", "  ww     ww", "   w    w", "   wgwwgw  K          ", "           KKKKKKKKKKKKKKKKrrrrrrrrrrrrrrrrrrr", "    r                        rr c C r R B rr", "                               rrrrrrrrrrr", "                                 KK  KK", "                             KKKKKKKKKKKKKK"],
    ] },
    OriginalArt { key: "add_santa.sleigh_right_resolved", frames: &[
        &["    *=\\   \\.", "", "                                 \\/??\\/??\\/?\\/", "                                   \\/?????\\/", "                                     \\^ ^ /", "                        ./--------(--(O)(o)", "((~~~~~~~~~~~~~~~))==============||  |    |", "  \\. * * * * * ./??????|,             \\__O", "    \\_________/????????|?||\\.____./||^||", "       ||??||??????????A?||?||?????||?||", "   (___||__||___)????????<>?<>?????<>?<>", ""],
        &["    *=\\   \\.", "", "                                 \\/??\\/??\\/?\\/", "                                   \\/?????\\/", "                                     \\^ ^ /", "                        ./--------(--(O)(o)", "((~~~~~~~~~~~~~~~))==============||  |    |", "  \\. * * * * * ./??????|,             \\__O", "    \\_________/????????|?||\\.____./||^||", "       ||??||??????????A?||?||?????||?||", "   (___||__||___)????????<>?<>?????<>?<>", ""],
        &["    *=\\   \\.", "", "                                 \\/??\\/??\\/?\\/", "                                   \\/?????\\/", "                                     \\^ ^ /", "                        ./--------(--(o)(O)", "((~~~~~~~~~~~~~~~))==============||  |    |", "  \\. * * * * * ./??????|,             \\__o", "    \\_________/????????|?||\\.____./||^||", "       ||??||??????????A?||?||?????||?||", "   (___||__||___)????????<>?<>?????<>?<>", ""],
        &["    *=\\   \\.", "", "                                 \\/??\\/??\\/?\\/", "                                   \\/?????\\/", "                                     \\^ ^ /", "                        ./--------(--(o)(O)", "((~~~~~~~~~~~~~~~))==============||  |    |", "  \\. * * * * * ./??????|,             \\__o", "    \\_________/????????|?||\\.____./||^||", "       ||??||??????????A?||?||?????||?||", "   (___||__||___)????????<>?<>?????<>?<>", ""],
    ] },
    OriginalArt { key: "add_santa.sleigh_color_right_resolved", frames: &[
        &["    WRR   RR", "", "                                 ww  ww  ww ww", "                                   ww     ww", "                                     w    w", "                                  K  wgwwgw", "rrrrrrrrrrrrrrrrrrrKKKKKKKKKKKKKKKK", "  rr B R r C c rr                        R", "    rrrrrrrrrrr", "       KK  KK", "   KKKKKKKKKKKKKK"],
        &["    WRR   RR", "", "                                 ww  ww  ww ww", "                                   ww     ww", "                                     w    w", "                                  K  wgwwgw", "rrrrrrrrrrrrrrrrrrrKKKKKKKKKKKKKKKK", "  rr B R r C c rr                        R", "    rrrrrrrrrrr", "       KK  KK", "   KKKKKKKKKKKKKK"],
        &["    WRR   RR", "", "                                 ww  ww  ww ww", "                                   ww     ww", "                                     w    w", "                                  K  wgwwgw", "rrrrrrrrrrrrrrrrrrrKKKKKKKKKKKKKKKK", "  rr B R r C c rr                        r", "    rrrrrrrrrrr", "       KK  KK", "   KKKKKKKKKKKKKK"],
        &["    WRR   RR", "", "                                 ww  ww  ww ww", "                                   ww     ww", "                                     w    w", "                                  K  wgwwgw", "rrrrrrrrrrrrrrrrrrrKKKKKKKKKKKKKKKK", "  rr B R r C c rr                        r", "    rrrrrrrrrrr", "       KK  KK", "   KKKKKKKKKKKKKK"],
    ] },
    OriginalArt { key: "add_santa.composite_left", frames: &[
        &["                                  ./   /=*    ", "                                 (_____)      ", "\\/?\\/??\\/??\\/                  __((^o^))__    ", "  \\/?????\\/                   /   (   )   \\   ", "   \\ ^ ^/                    / |   ( )   | \\  ", "   (o)(O)--)--------\\.      ''(~~~~~~~~~~~)'' ", "   |    |  ||==============((~~~~~~~~~~~~~~~))", "    O__/             ,|??????\\. * * * * * ./  ", "      ||^||\\.____./||?|????????\\_________/    ", "      ||?||?????||?||?A??????????||??||       ", "      <>?<>?????<>?<>????????(___||__||___)   "],
        &["                                  ./   /=*    ", "                            ...  (_____)      ", "\\/?\\/??\\/??\\/                \\ \\_((^o^))__    ", "  \\/?????\\/                   \\   (   )   \\   ", "   \\ ^ ^/                      |   ( )   | \\  ", "   (o)(O)--)--------\\.        (~~~~~~~~~~~)'' ", "   |    |  ||==============((~~~~~~~~~~~~~~~))", "    O__/             ,|??????\\. * * * * * ./  ", "      ||^||\\.____./||?|????????\\_________/    ", "      ||?||?????||?||?A??????????||??||       ", "      <>?<>?????<>?<>????????(___||__||___)   "],
        &["                                  ./   /=*    ", "                                 (_____)  ... ", "\\/?\\/??\\/??\\/                  __((^o^))_/ /  ", "  \\/?????\\/                   /   (   )   /   ", "   \\ ^ ^/                    / |   ( )   |    ", "   (O)(o)--)--------\\.      ''(~~~~~~~~~~~)   ", "   |    |  ||==============((~~~~~~~~~~~~~~~))", "    o__/             ,|??????\\. * * * * * ./  ", "      ||^||\\.____./||?|????????\\_________/    ", "      ||?||?????||?||?A??????????||??||       ", "      <>?<>?????<>?<>????????(___||__||___)   "],
        &["                                  ./   /=*    ", "                            ...  (_____)  ... ", "\\/?\\/??\\/??\\/                \\ \\_((^o^))_/ /  ", "  \\/?????\\/                   \\   (   )   /   ", "   \\ ^ ^/                      |   ( )   |    ", "   (O)(o)--)--------\\.        (~~~~~~~~~~~)   ", "   |    |  ||==============((~~~~~~~~~~~~~~~))", "    o__/             ,|??????\\. * * * * * ./  ", "      ||^||\\.____./||?|????????\\_________/    ", "      ||?||?????||?||?A??????????||??||       ", "      <>?<>?????<>?<>????????(___||__||___)   "],
    ] },
    OriginalArt { key: "add_santa.composite_mask_left", frames: &[
        &["                                  RR   RRW    ", "                                 WWWWWWW      ", "ww ww  ww  ww                  RRwwbrbwwRR    ", "  ww     ww                   R   w   w   R   ", "   w    w                    R R   w w   R R  ", "   wgwwgw  K                WWwWWWWWWWWWWWwWW ", "           KKKKKKKKKKKKKKKKrrrrrrrrrrrrrrrrrrr", "    R                        rr c C r R B rr  ", "                               rrrrrrrrrrr    ", "                                 KK  KK       ", "                             KKKKKKKKKKKKKK   "],
        &["                                  RR   RRW    ", "                            WWW  WWWWWWW      ", "ww ww  ww  ww                R RRwwbrbwwRR    ", "  ww     ww                   R   w   w   R   ", "   w    w                      R   w w   R R  ", "   wgwwgw  K                  wWWWWWWWWWWWwWW ", "           KKKKKKKKKKKKKKKKrrrrrrrrrrrrrrrrrrr", "    R                        rr c C r R B rr  ", "                               rrrrrrrrrrr    ", "                                 KK  KK       ", "                             KKKKKKKKKKKKKK   "],
        &["                                  RR   RRW    ", "                                 wWWWWWw  WWW ", "ww ww  ww  ww                  RRwwbrbwwRR R  ", "  ww     ww                   R   w   w   R   ", "   w    w                    R R   w w   R    ", "   wgwwgw  K                WWwWWWWWWWWWWWw   ", "           KKKKKKKKKKKKKKKKrrrrrrrrrrrrrrrrrrr", "    r                        rr c C r R B rr  ", "                               rrrrrrrrrrr    ", "                                 KK  KK       ", "                             KKKKKKKKKKKKKK   "],
        &["                                  RR   RRW    ", "                            WWW  wWWWWWw  WWW ", "ww ww  ww  ww                R RRwwbrbwwRR R  ", "  ww     ww                   R   w   w   R   ", "   w    w                      R   w w   R    ", "   wgwwgw  K                  wWWWWWWWWWWWw   ", "           KKKKKKKKKKKKKKKKrrrrrrrrrrrrrrrrrrr", "    r                        rr c C r R B rr  ", "                               rrrrrrrrrrr    ", "                                 KK  KK       ", "                             KKKKKKKKKKKKKK   "],
    ] },
    OriginalArt { key: "add_santa.composite_right", frames: &[
        &["    *=\\   \\.                                  ", "      (_____)                                 ", "    __((^o^))__                  \\/??\\/??\\/?\\/", "   /   (   )   \\                   \\/?????\\/  ", "  / |   ( )   | \\                    \\^ ^ /   ", " ''(~~~~~~~~~~~)''      ./--------(--(O)(o)   ", "((~~~~~~~~~~~~~~~))==============||  |    |   ", "  \\. * * * * * ./??????|,             \\__O    ", "    \\_________/????????|?||\\.____./||^||      ", "       ||??||??????????A?||?||?????||?||      ", "   (___||__||___)????????<>?<>?????<>?<>      ", "                                              "],
        &["    *=\\   \\.                                  ", " ...  (_____)                                 ", "  \\ \\_((^o^))__                  \\/??\\/??\\/?\\/", "   \\   (   )   \\                   \\/?????\\/  ", "    |   ( )   | \\                    \\^ ^ /   ", "   (~~~~~~~~~~~)''      ./--------(--(O)(o)   ", "((~~~~~~~~~~~~~~~))==============||  |    |   ", "  \\. * * * * * ./??????|,             \\__O    ", "    \\_________/????????|?||\\.____./||^||      ", "       ||??||??????????A?||?||?????||?||      ", "   (___||__||___)????????<>?<>?????<>?<>      ", "                                              "],
        &["    *=\\   \\.                                  ", "      (_____)  ...                            ", "    __((^o^))_/ /                \\/??\\/??\\/?\\/", "   /   (   )   /                   \\/?????\\/  ", "  / |   ( )   |                      \\^ ^ /   ", " ''(~~~~~~~~~~~)        ./--------(--(o)(O)   ", "((~~~~~~~~~~~~~~~))==============||  |    |   ", "  \\. * * * * * ./??????|,             \\__o    ", "    \\_________/????????|?||\\.____./||^||      ", "       ||??||??????????A?||?||?????||?||      ", "   (___||__||___)????????<>?<>?????<>?<>      ", "                                              "],
        &["    *=\\   \\.                                  ", " ...  (_____)  ...                            ", "  \\ \\_((^o^))_/ /                \\/??\\/??\\/?\\/", "   \\   (   )   /                   \\/?????\\/  ", "    |   ( )   |                      \\^ ^ /   ", "   (~~~~~~~~~~~)        ./--------(--(o)(O)   ", "((~~~~~~~~~~~~~~~))==============||  |    |   ", "  \\. * * * * * ./??????|,             \\__o    ", "    \\_________/????????|?||\\.____./||^||      ", "       ||??||??????????A?||?||?????||?||      ", "   (___||__||___)????????<>?<>?????<>?<>      ", "                                              "],
    ] },
    OriginalArt { key: "add_santa.composite_mask_right", frames: &[
        &["    WRR   RR                                  ", "      WWWWWWW                                 ", "    RRwwbrbwwRR                  ww  ww  ww ww", "   R   w   w   R                   ww     ww  ", "  R R   w w   R R                    w    w   ", " WWwWWWWWWWWWWWwWW                K  wgwwgw   ", "rrrrrrrrrrrrrrrrrrrKKKKKKKKKKKKKKKK           ", "  rr B R r C c rr                        R    ", "    rrrrrrrrrrr                               ", "       KK  KK                                 ", "   KKKKKKKKKKKKKK                             "],
        &["    WRR   RR                                  ", " WWW  WWWWWWW                                 ", "  R RRwwbrbwwRR                  ww  ww  ww ww", "   R   w   w   R                   ww     ww  ", "    R   w w   R R                    w    w   ", "   wWWWWWWWWWWWwWW                K  wgwwgw   ", "rrrrrrrrrrrrrrrrrrrKKKKKKKKKKKKKKKK           ", "  rr B R r C c rr                        R    ", "    rrrrrrrrrrr                               ", "       KK  KK                                 ", "   KKKKKKKKKKKKKK                             "],
        &["    WRR   RR                                  ", "      wWWWWWw  WWW                            ", "    RRwwbrbwwRR R                ww  ww  ww ww", "   R   w   w   R                   ww     ww  ", "  R R   w w   R                      w    w   ", " WWwWWWWWWWWWWWw                  K  wgwwgw   ", "rrrrrrrrrrrrrrrrrrrKKKKKKKKKKKKKKKK           ", "  rr B R r C c rr                        r    ", "    rrrrrrrrrrr                               ", "       KK  KK                                 ", "   KKKKKKKKKKKKKK                             "],
        &["    WRR   RR                                  ", " WWW  wWWWWWw  WWW                            ", "  R RRwwbrbwwRR R                ww  ww  ww ww", "   R   w   w   R                   ww     ww  ", "    R   w w   R                      w    w   ", "   wWWWWWWWWWWWw                  K  wgwwgw   ", "rrrrrrrrrrrrrrrrrrrKKKKKKKKKKKKKKKK           ", "  rr B R r C c rr                        r    ", "    rrrrrrrrrrr                               ", "       KK  KK                                 ", "   KKKKKKKKKKKKKK                             "],
    ] },
    OriginalArt { key: "add_ducks.ducks_resolved", frames: &[
        &["                             ,~~.", "                            (  9 )-_,", "                       (\\___ )=='-'", "                        \\ .   ) )", "    _???????_???????_????\\ `-' /", " __(.)>??__(.)>??__(o)<???`~j-'", "\\___)???\\___)???\\___)?????? \"=:"],
        &["                             ,~~.", "                            (  9 )-_,", "                       (\\___ )=='-'", "                        \\ .   ) )", "    _???????_???????_????\\ `-' /", " __(.)>??__(.)>??__(o)<???`~^-'", "\\___)???\\___)???\\___)??????/=\\=:"],
        &["                             ,~~.", "                            (  9 )-_,", "                       (\\___ )=='-'", "                        \\ .   ) )", "    _???????_???????_????\\ `-' /", " __(.)>??__(.)>??__(o)<???`~j-'", "\\___)???\\___)???\\___)?????? \"=:"],
        &["                             ,~~.", "                            (  9 )-_,", "                       (\\___ )=='-'", "                        \\ .   ) )", "    _???????_???????_????\\ `-' /", " __(.)>??__(.)>??__(o)<???`~^-'", "\\___)???\\___)???\\___)??????/=\\=:"],
        &["                             ,~~.", "                            (  9 )-_,", "                       (\\___ )=='-'", "                        \\ .   ) )", "    _???????_???????_????\\ `-' /", " __(.)>??__(o)<??__(.)>???`~j-'", "\\___)???\\___)???\\___)?????? \"=:"],
        &["                             ,~~.", "                            (  9 )-_,", "                       (\\___ )=='-'", "                        \\ .   ) )", "    _???????_???????_????\\ `-' /", " __(.)>??__(o)<??__(.)>???`~^-'", "\\___)???\\___)???\\___)??????/=\\=:"],
        &["                             ,~~.", "                            (  9 )-_,", "                       (\\___ )=='-'", "                        \\ .   ) )", "    _???????_???????_????\\ `-' /", " __(.)>??__(o)<??__(.)>???`~j-'", "\\___)???\\___)???\\___)?????? \"=:"],
        &["                             ,~~.", "                            (  9 )-_,", "                       (\\___ )=='-'", "                        \\ .   ) )", "    _???????_???????_????\\ `-' /", " __(.)>??__(o)<??__(.)>???`~^-'", "\\___)???\\___)???\\___)??????/=\\=:"],
        &["                             ,~~.", "                            (  9 )-_,", "                       (\\___ )=='-'", "                        \\ .   ) )", "    _???????_???????_????\\ `-' /", " __(o)<??__(.)>??__(.)>???`~j-'", "\\___)???\\___)???\\___)?????? \"=:"],
        &["                             ,~~.", "                            (  9 )-_,", "                       (\\___ )=='-'", "                        \\ .   ) )", "    _???????_???????_????\\ `-' /", " __(o)<??__(.)>??__(.)>???`~^-'", "\\___)???\\___)???\\___)??????/=\\=:"],
        &["                             ,~~.", "                            (  9 )-_,", "                       (\\___ )=='-'", "                        \\ .   ) )", "    _???????_???????_????\\ `-' /", " __(o)<??__(.)>??__(.)>???`~j-'", "\\___)???\\___)???\\___)?????? \"=:"],
        &["                             ,~~.", "                            (  9 )-_,", "                       (\\___ )=='-'", "                        \\ .   ) )", "    _???????_???????_????\\ `-' /", " __(o)<??__(.)>??__(.)>???`~^-'", "\\___)???\\___)???\\___)??????/=\\=:"],
        &["                             ,~~.", "                            (  9 )-_,", "                       (\\___ )=='-'", "                        \\ .   ) )", "    _???????_???????_????\\ `-' /", " __(.)>??__(.)>??__(.)>???`~j-'", "\\___)???\\___)???\\___)?????? \"=:"],
        &["                             ,~~.", "                            (  9 )-_,", "                       (\\___ )=='-'", "                        \\ .   ) )", "    _???????_???????_????\\ `-' /", " __(.)>??__(.)>??__(.)>???`~^-'", "\\___)???\\___)???\\___)??????/=\\=:"],
        &["                             ,~~.", "                            (  9 )-_,", "                       (\\___ )=='-'", "                        \\ .   ) )", "    _???????_???????_????\\ `-' /", " __(.)>??__(.)>??__(.)>???`~j-'", "\\___)???\\___)???\\___)?????? \"=:"],
        &["                             ,~~.", "                            (  9 )-_,", "                       (\\___ )=='-'", "                        \\ .   ) )", "    _???????_???????_????\\ `-' /", " __(.)>??__(.)>??__(.)>???`~^-'", "\\___)???\\___)???\\___)??????/=\\=:"],
    ] },
    OriginalArt { key: "add_ducks.mask_resolved", frames: &[
        &["                             GGGG", "                            G  B Gyyy", "                       wwwww wWWGyy", "                        w w   K K", "    Y       Y       Y    w www K", " YYYBYy  YYYBYy  YYYBYy   wwyKK", "YYYYY   YYYYY   YYYYY      yyyyy"],
        &["                             GGGG", "                            G  B Gyyy", "                       wwwww wWWGyy", "                        w w   K K", "    Y       Y       Y    w www K", " YYYBYy  YYYBYy  YYYBYy   wwyKK", "YYYYY   YYYYY   YYYYY      yyyyy"],
        &["                             GGGG", "                            G  B Gyyy", "                       wwwww wWWGyy", "                        w w   K K", "    Y       Y       Y    w www K", " YYYBYy  YYYBYy  YYYBYy   wwyKK", "YYYYY   YYYYY   YYYYY      yyyyy"],
        &["                             GGGG", "                            G  B Gyyy", "                       wwwww wWWGyy", "                        w w   K K", "    Y       Y       Y    w www K", " YYYBYy  YYYBYy  YYYBYy   wwyKK", "YYYYY   YYYYY   YYYYY      yyyyy"],
        &["                             GGGG", "                            G  B Gyyy", "                       wwwww wWWGyy", "                        w w   K K", "    Y       Y       Y    w www K", " YYYBYy  YYYBYy  YYYBYy   wwyKK", "YYYYY   YYYYY   YYYYY      yyyyy"],
        &["                             GGGG", "                            G  B Gyyy", "                       wwwww wWWGyy", "                        w w   K K", "    Y       Y       Y    w www K", " YYYBYy  YYYBYy  YYYBYy   wwyKK", "YYYYY   YYYYY   YYYYY      yyyyy"],
        &["                             GGGG", "                            G  B Gyyy", "                       wwwww wWWGyy", "                        w w   K K", "    Y       Y       Y    w www K", " YYYBYy  YYYBYy  YYYBYy   wwyKK", "YYYYY   YYYYY   YYYYY      yyyyy"],
        &["                             GGGG", "                            G  B Gyyy", "                       wwwww wWWGyy", "                        w w   K K", "    Y       Y       Y    w www K", " YYYBYy  YYYBYy  YYYBYy   wwyKK", "YYYYY   YYYYY   YYYYY      yyyyy"],
        &["                             GGGG", "                            G  B Gyyy", "                       wwwww wWWGyy", "                        w w   K K", "    Y       Y       Y    w www K", " YYYBYy  YYYBYy  YYYBYy   wwyKK", "YYYYY   YYYYY   YYYYY      yyyyy"],
        &["                             GGGG", "                            G  B Gyyy", "                       wwwww wWWGyy", "                        w w   K K", "    Y       Y       Y    w www K", " YYYBYy  YYYBYy  YYYBYy   wwyKK", "YYYYY   YYYYY   YYYYY      yyyyy"],
        &["                             GGGG", "                            G  B Gyyy", "                       wwwww wWWGyy", "                        w w   K K", "    Y       Y       Y    w www K", " YYYBYy  YYYBYy  YYYBYy   wwyKK", "YYYYY   YYYYY   YYYYY      yyyyy"],
        &["                             GGGG", "                            G  B Gyyy", "                       wwwww wWWGyy", "                        w w   K K", "    Y       Y       Y    w www K", " YYYBYy  YYYBYy  YYYBYy   wwyKK", "YYYYY   YYYYY   YYYYY      yyyyy"],
        &["                             GGGG", "                            G  B Gyyy", "                       wwwww wWWGyy", "                        w w   K K", "    Y       Y       Y    w www K", " YYYBYy  YYYBYy  YYYBYy   wwyKK", "YYYYY   YYYYY   YYYYY      yyyyy"],
        &["                             GGGG", "                            G  B Gyyy", "                       wwwww wWWGyy", "                        w w   K K", "    Y       Y       Y    w www K", " YYYBYy  YYYBYy  YYYBYy   wwyKK", "YYYYY   YYYYY   YYYYY      yyyyy"],
        &["                             GGGG", "                            G  B Gyyy", "                       wwwww wWWGyy", "                        w w   K K", "    Y       Y       Y    w www K", " YYYBYy  YYYBYy  YYYBYy   wwyKK", "YYYYY   YYYYY   YYYYY      yyyyy"],
        &["                             GGGG", "                            G  B Gyyy", "                       wwwww wWWGyy", "                        w w   K K", "    Y       Y       Y    w www K", " YYYBYy  YYYBYy  YYYBYy   wwyKK", "YYYYY   YYYYY   YYYYY      yyyyy"],
    ] },
];

#[rustfmt::skip]
pub fn find(key: &str) -> Option<&'static OriginalArt> {
    ORIGINAL_ART.iter().find(|art| art.key == key)
}
