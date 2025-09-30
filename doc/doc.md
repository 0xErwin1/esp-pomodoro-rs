# 

A homemade pomodoro with an EPS32.

## What is the goal?

### POC

I want a homemade pomodoro with an ESP32. For the proof of concept (POC), I want to have only three modes: work, short break, and long break.
By default, work will be 30 minutes, short break will be 10 minutes, and long break will be 15 minutes.
All information will be sent to the serial port, because I don't have a screen to display it yet.

This will have a speaker where the pomodoro notifies the user when the timer finishes.
Two buttons: one to stop the timer and another to switch to the next current mode.

I'd like to use the dual-core EPS32 has. So, I'll use multithreading and multiprocess.

#### Materials

- ESP32-S
- 2x buttons
- Protoboard
- Jumpers
- Speaker

###  MVP

Everything that is in the POC plus:

I'm going to use the Firebeetle 2 ESP32-E which have battery module.

- Battery
- Screen: where show the timer, mode, battery status, and additional information.
- Menu to edit settings such as: mode time, Wi-Fi connection, speaker volume
- Pilot LEDs: show information like if the device is turn on, status code if something went wrong, etc.
- Potentiometer: to increase/decrease timers more quickly and easily. And maybe, use it to navigate through menus.

#### Materials

- Firebeetle 2 ESP32-E
- 2x buttons
- Protoboard
- Jumpers
- Speaker
- LEDs
- Potentiometer
- OLED Screen
- Battery
