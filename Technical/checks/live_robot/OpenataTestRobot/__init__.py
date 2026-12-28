"""Test robot for Ableton Live: lets a program on this same computer work a test Set.

Live loads this folder as a "control surface". It does nothing until a client with the right key
connects. See README.md in Technical/checks/live_robot of the Openata project.
"""


def create_instance(c_instance):
    from .robot import Robot

    return Robot(c_instance)
