#include <stdio.h>

int main() {
    FILE *f = fopen("input.txt", "r");
    int i, j, n, c[1000] = {0}, least;
    long long p = 1;
    while (fscanf(f, "%d", &n) == 1) c[n]++;
    for (j = 0; j < 3; j++) {
        least = -1;
        for(i = 0; i < 1000; i++)
            if (c[i] > 0 && 
                (least == -1 || c[i] < c[least])) {
                least = i;
            }
        p *= least;
        c[least] = 0;
    }
    printf("%lld\n", p);
    fclose(f);
}

