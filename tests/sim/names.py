# The robot of names.bear: `python names.py <folder with names.py>`.
import sys

sys.path.insert(0, sys.argv[1])
import names

clock = [0.0]
lamp = []


def run(seconds):
    clock[0] += seconds


names.time(now=lambda: clock[0], sleep=run)
names.motor("lamp", lamp.append)
print(names.look(), names.call(), names.give(), names.time_(), names.sensor_(), names.ran(), names.stop(), lamp)
names.bearhug_look()
names.main()
print("a second main:", hasattr(names, "main_"))
names.bearhug_stop()
