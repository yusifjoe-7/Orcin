#include<stdio.h>
#include <stdbool.h>

void print_int_value(int value){
    printf("%d\n", value);
}

void print_float_value(double value){
    printf("%.2f\n", value);
}

void print_bool_value(bool value) {
    printf("%s\n", value ? "true" : "false");
}