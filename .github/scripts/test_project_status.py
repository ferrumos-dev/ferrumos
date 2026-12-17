"""Exercise Project transitions without contacting GitHub or using a token."""

import unittest
from copy import deepcopy

from project_status import plan_updates


REPOSITORY = "example/kernel"
PROJECT = "https://github.com/orgs/example/projects/1"


def connection(*nodes):
    return {"nodes": list(nodes), "pageInfo": {"hasNextPage": False}}


def task(number, option="active"):
    return {
        "number": number,
        "state": "OPEN",
        "repository": {"nameWithOwner": REPOSITORY},
        "projectItems": connection({
            "id": f"item-{number}",
            "project": {
                "id": "board", "url": PROJECT, "closed": False,
                "field": {"id": "status", "options": [
                    {"name": "In progress", "id": "active"},
                    {"name": "Done", "id": "complete"},
                ]},
            },
            "fieldValueByName": {"optionId": option},
        }),
    }


class ProjectStatusTests(unittest.TestCase):
    def setUp(self):
        self.review = {
            "state": "APPROVED", "authorAssociation": "MEMBER",
            "author": {"login": "reviewer"}, "commit": {"oid": "latest"},
            "submittedAt": "2026-12-17T10:00:00Z",
        }
        self.pr = {
            "state": "OPEN", "headRefOid": "latest", "baseRefName": "main",
            "reviewDecision": None, "author": {"login": "author"},
            "latestOpinionatedReviews": connection(self.review),
            "closingIssuesReferences": connection(task(15)),
        }

    def merge(self):
        self.pr.update(state="MERGED", mergedAt="2026-12-17T11:00:00Z")

    def plan(self):
        return plan_updates(self.pr, REPOSITORY, PROJECT)

    def test_open_pr_is_read_only_and_requires_active_tasks(self):
        self.assertEqual(self.plan(), [])
        for issues in (connection(), connection(task(15, "complete")), connection(task(15, "todo"))):
            self.pr["closingIssuesReferences"] = issues
            with self.assertRaises(ValueError):
                self.plan()

    def test_approved_merge_finishes_remaining_items_on_retry(self):
        self.merge()
        self.pr["closingIssuesReferences"] = connection(task(15, "complete"), task(16))
        self.assertEqual(self.plan(), [(16, {
            "project": "board", "item": "item-16", "field": "status", "done": "complete",
        })])

    def test_no_update_for_unmerged_closed_or_unapproved_changes(self):
        self.pr["state"] = "CLOSED"
        with self.assertRaises(ValueError):
            self.plan()
        self.merge()
        for change in ({"state": "CHANGES_REQUESTED"}, {"authorAssociation": "NONE"},
                       {"commit": {"oid": "old"}}, {"author": self.pr["author"]},
                       {"submittedAt": "2026-12-17T12:00:00Z"}):
            self.pr["latestOpinionatedReviews"] = connection({**self.review, **change})
            with self.subTest(change=change), self.assertRaises(ValueError):
                self.plan()
        self.pr["latestOpinionatedReviews"] = connection(self.review)
        self.pr["reviewDecision"] = "CHANGES_REQUESTED"
        with self.assertRaises(ValueError):
            self.plan()

    def test_all_links_must_be_local_visible_and_complete_before_any_write(self):
        self.merge()
        missing = task(16)
        missing["projectItems"] = connection()
        foreign = task(17)
        foreign["repository"]["nameWithOwner"] = "other/repo"
        truncated = deepcopy(self.pr["closingIssuesReferences"])
        truncated["pageInfo"]["hasNextPage"] = True
        for items in (connection(task(15), missing), connection(foreign), truncated):
            self.pr["closingIssuesReferences"] = items
            with self.assertRaises(ValueError):
                self.plan()

    def test_another_board_cannot_supply_the_status(self):
        with self.assertRaises(ValueError):
            plan_updates(self.pr, REPOSITORY, PROJECT + "2")
