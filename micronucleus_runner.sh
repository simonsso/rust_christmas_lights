#!/bin/sh
set -e

SRC="$1"
echo "$@"
avr-objcopy -j .text -j .data -O ihex "$SRC" "$SRC.ihex"
avr-size --format=avr --mcu="${DEVICE:-attiny85}" "$SRC"
micronucleus --run "$SRC.ihex"
