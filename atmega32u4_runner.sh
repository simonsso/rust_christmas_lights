#!/bin/sh
set -e

SRC="$1"

avr-objcopy -j .text -j .data -O ihex "$SRC" "$SRC.ihex"
avr-size --format=avr --mcu=atmega32u4 "$SRC"

PORT="${BEETLE_PORT:-/dev/ttyACM0}"
avrdude -v -p m32u4 -c avr109 -P "$PORT" -b 115200 \
  -U "flash:w:$SRC.ihex:i"
