#!/bin/sh
set -eu
exec "${CXX:-c++}" -std=c++20 -O3 -Wall -Wextra main.cpp -o bench
