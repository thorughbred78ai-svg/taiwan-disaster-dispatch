# Emergency team workflow

POST /api/emergency-team/workflow with caller-supplied alert_level 0-4, affected_people, teams_available, shelters_open, roads_blocked, human_approved. Returns phase and alert/notify/dispatch/evacuate/recovery task states; missing inputs are cannot_judge. Draft only, not official alert/evacuation order.
