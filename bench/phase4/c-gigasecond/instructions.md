# Instructions

Your task is to determine the date and time one gigasecond after a certain date.

A gigasecond is one thousand million seconds.
That is a one with nine zeros after it.

If you were born on _January 24th, 2015 at 22:00 (10:00:00pm)_, then you would be a gigasecond old on _October 2nd, 2046 at 23:46:40 (11:46:40pm)_.

# Instructions append

## Use UTC

To solve this problem, you'll need to convert a `time_t` value into a `struct tm` value.
The [`time.h`][time.h] library gives you two functions to do this.
Make sure you use the one that results in a calendar time expressed in **UTC**.

[time.h]: https://en.cppreference.com/c/chrono
