#include <stdio.h>

// Comment markers inside literals must not open or close comments.
int main(void) {
    const char *glob = "src/*.c";
    char quote = '"'; /* a real comment */
    const char *tricky = "\" /* still a string";
    char slash = '/', star = '*';
    printf("/* not a comment */\n");
    /* a real
       multi-line comment */
    return 0;
}
