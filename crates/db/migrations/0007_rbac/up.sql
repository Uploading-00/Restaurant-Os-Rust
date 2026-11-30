-- Replace M1 colon permissions with the full dot-key RBAC set.
DELETE FROM role_permissions;

INSERT INTO role_permissions (role, permission) VALUES
  ('owner','catalog.read'),('owner','catalog.write'),('owner','availability.write'),
  ('owner','users.read'),('owner','users.write'),('owner','roles.write'),
  ('owner','branch.read'),('owner','branch.write'),
  ('owner','orders.create'),('owner','orders.read'),('owner','orders.void'),('owner','orders.refund'),('owner','orders.discount'),('owner','orders.reprint'),
  ('owner','kds.read'),('owner','kds.write'),
  ('owner','shifts.open'),('owner','shifts.close'),('owner','shifts.force_close'),('owner','cash.move'),('owner','drawer.open'),
  ('owner','reports.read'),('owner','audit.read'),
  ('owner','floor.read'),('owner','floor.write'),('owner','waiter.serve'),('owner','customer.view'),
  ('owner','inventory.read'),('owner','inventory.write'),('owner','inventory.approve'),
  ('owner','purchases.read'),('owner','purchases.write'),('owner','purchases.approve'),
  ('owner','accounting.read'),('owner','accounting.write'),('owner','accounting.approve'),('owner','accounting.close'),
  ('owner','employees.read'),('owner','employees.write'),('owner','attendance.read'),('owner','attendance.write'),
  ('owner','customers.read'),('owner','customers.write'),
  ('owner','delivery.read'),('owner','delivery.write'),('owner','delivery.dispatch'),

  ('global_manager','catalog.read'),('global_manager','catalog.write'),('global_manager','availability.write'),
  ('global_manager','users.read'),('global_manager','users.write'),('global_manager','roles.write'),
  ('global_manager','branch.read'),('global_manager','branch.write'),
  ('global_manager','orders.create'),('global_manager','orders.read'),('global_manager','orders.void'),('global_manager','orders.refund'),('global_manager','orders.discount'),('global_manager','orders.reprint'),
  ('global_manager','kds.read'),('global_manager','kds.write'),
  ('global_manager','shifts.open'),('global_manager','shifts.close'),('global_manager','shifts.force_close'),('global_manager','cash.move'),('global_manager','drawer.open'),
  ('global_manager','reports.read'),('global_manager','audit.read'),
  ('global_manager','floor.read'),('global_manager','floor.write'),('global_manager','customer.view'),
  ('global_manager','inventory.read'),('global_manager','inventory.write'),
  ('global_manager','purchases.read'),('global_manager','purchases.write'),
  ('global_manager','accounting.read'),
  ('global_manager','employees.read'),('global_manager','attendance.read'),
  ('global_manager','customers.read'),
  ('global_manager','delivery.read'),('global_manager','delivery.write'),

  ('branch_manager','catalog.read'),('branch_manager','catalog.write'),('branch_manager','availability.write'),
  ('branch_manager','branch.read'),('branch_manager','branch.write'),
  ('branch_manager','orders.create'),('branch_manager','orders.read'),('branch_manager','orders.void'),('branch_manager','orders.refund'),('branch_manager','orders.discount'),('branch_manager','orders.reprint'),
  ('branch_manager','kds.read'),('branch_manager','kds.write'),
  ('branch_manager','shifts.open'),('branch_manager','shifts.close'),('branch_manager','shifts.force_close'),('branch_manager','cash.move'),('branch_manager','drawer.open'),
  ('branch_manager','reports.read'),('branch_manager','audit.read'),

  ('cashier','catalog.read'),('cashier','availability.write'),
  ('cashier','orders.create'),('cashier','orders.read'),
  ('cashier','shifts.open'),('cashier','shifts.close'),

  ('kitchen','catalog.read'),('kitchen','availability.write'),('kitchen','kds.read'),('kitchen','kds.write'),

  ('waiter','catalog.read'),('waiter','orders.create'),('waiter','orders.read'),
  ('waiter','floor.read'),('waiter','floor.write'),('waiter','waiter.serve'),('waiter','customer.view'),

  ('stockkeeper','inventory.read'),('stockkeeper','inventory.write'),('stockkeeper','purchases.read'),('stockkeeper','purchases.write'),

  ('accountant','reports.read'),('accountant','audit.read'),
  ('accountant','inventory.read'),('accountant','purchases.read'),('accountant','purchases.approve'),
  ('accountant','accounting.read'),('accountant','accounting.write');
